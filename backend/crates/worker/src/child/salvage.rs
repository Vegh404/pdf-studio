//! Menyelamatkan PDF yang daftar isinya hilang, misalnya karena unduhannya terputus.
//!
//! Semua objek yang masih utuh dicari langsung di dalam file, lalu ditulis ulang bersama daftar
//! halaman baru. Isinya tidak diperbaiki di sini; qpdf yang merapikan sisanya.

use std::{
    collections::{BTreeMap, HashSet},
    ffi::OsString,
    io::Read,
};

use flate2::read::ZlibDecoder;

use super::{Refusal, Result};

const MAX_INFLATED: usize = 256 * 1024 * 1024;
const MAX_DEPTH: usize = 64;
/// Bisa diwariskan dari daftar halaman yang ikut hilang.
const INHERITED: [&[u8]; 4] = [b"MediaBox", b"CropBox", b"Resources", b"Rotate"];

struct Found {
    generation: u32,
    body: Vec<u8>,
    /// Urutan kemunculan di dalam file.
    order: usize,
}

type Objects = BTreeMap<u32, Found>;

/// `<input> <output>`
pub fn run(args: &[OsString]) -> Result<()> {
    let [input, output] = args else {
        return Err("argumen tidak lengkap".into());
    };
    let rebuilt = rebuild(&std::fs::read(input)?).ok_or(Refusal::Corrupt)?;
    std::fs::write(output, rebuilt)?;
    Ok(())
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | 0 | 12)
}

fn is_delimiter(byte: u8) -> bool {
    b"()<>[]{}/%".contains(&byte)
}

fn skip_space(bytes: &[u8], mut at: usize) -> usize {
    while let Some(&byte) = bytes.get(at) {
        if byte == b'%' {
            while bytes.get(at).is_some_and(|b| !matches!(b, b'\r' | b'\n')) {
                at += 1;
            }
        } else if is_space(byte) {
            at += 1;
        } else {
            break;
        }
    }
    at
}

fn find(bytes: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    let rest = bytes.get(from..)?;
    rest.windows(needle.len())
        .position(|window| window == needle)
        .map(|at| from + at)
}

/// Akhir dari satu nilai PDF yang dimulai di `at`. `None` jika nilainya terpotong.
fn value_end(bytes: &[u8], at: usize) -> Option<usize> {
    let (mut at, mut open) = (at, 0_usize);
    loop {
        at = skip_space(bytes, at);
        match *bytes.get(at)? {
            b'(' => {
                let mut depth = 0_usize;
                loop {
                    match *bytes.get(at)? {
                        b'\\' => at += 1,
                        b'(' => depth += 1,
                        b')' => depth -= 1,
                        _ => {}
                    }
                    at += 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
            b'<' if bytes.get(at + 1) == Some(&b'<') => {
                open += 1;
                at += 2;
            }
            b'>' if bytes.get(at + 1) == Some(&b'>') => {
                open = open.checked_sub(1)?;
                at += 2;
            }
            b'<' => at = find(bytes, b">", at)? + 1,
            b'[' => {
                open += 1;
                at += 1;
            }
            b']' => {
                open = open.checked_sub(1)?;
                at += 1;
            }
            b'/' => {
                at += 1;
                at = word_end(bytes, at);
            }
            _ => {
                let end = word_end(bytes, at);
                if end == at {
                    return None;
                }
                at = end;
            }
        }
        if open == 0 {
            return Some(at);
        }
    }
}

fn word_end(bytes: &[u8], mut at: usize) -> usize {
    while bytes
        .get(at)
        .is_some_and(|&byte| !is_space(byte) && !is_delimiter(byte))
    {
        at += 1;
    }
    at
}

fn number(bytes: &[u8]) -> Option<u32> {
    std::str::from_utf8(bytes).ok()?.trim().parse().ok()
}

/// `12 0 R`, dan posisi setelahnya.
fn reference(bytes: &[u8], at: usize) -> Option<(u32, usize)> {
    let start = skip_space(bytes, at);
    let end = word_end(bytes, start);
    let id = number(&bytes[start..end])?;
    let start = skip_space(bytes, end);
    let end = word_end(bytes, start);
    number(&bytes[start..end])?;
    let start = skip_space(bytes, end);
    let end = word_end(bytes, start);
    (&bytes[start..end] == b"R").then_some((id, end))
}

/// Isi dictionary tingkat pertama. Kosong jika `body` bukan dictionary.
fn entries(body: &[u8]) -> Vec<(&[u8], &[u8])> {
    let mut found = Vec::new();
    let mut at = skip_space(body, 0);
    if !body[at..].starts_with(b"<<") {
        return found;
    }
    at += 2;
    loop {
        at = skip_space(body, at);
        if body.get(at) != Some(&b'/') {
            return found;
        }
        let end = word_end(body, at + 1);
        let key = &body[at + 1..end];
        let start = skip_space(body, end);
        let after = reference(body, start)
            .map(|(_, after)| after)
            .or_else(|| value_end(body, start));
        let Some(after) = after else {
            return found;
        };
        found.push((key, &body[start..after]));
        at = after;
    }
}

fn get<'a>(body: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    entries(body)
        .into_iter()
        .find_map(|(name, value)| (name == key).then_some(value))
}

fn is_type(body: &[u8], name: &[u8]) -> bool {
    get(body, b"Type").is_some_and(|value| value.strip_prefix(b"/") == Some(name))
}

/// Membaca nomor dan generasi tepat sebelum kata `obj` di posisi `at`.
fn object_id(bytes: &[u8], at: usize) -> Option<(u32, u32)> {
    let mut end = at;
    let mut numbers = [0; 2];
    for slot in numbers.iter_mut().rev() {
        let mut stop = end;
        while stop > 0 && is_space(bytes[stop - 1]) {
            stop -= 1;
        }
        let mut start = stop;
        while start > 0 && bytes[start - 1].is_ascii_digit() {
            start -= 1;
        }
        *slot = number(&bytes[start..stop])?;
        end = start;
    }
    Some((numbers[0], numbers[1]))
}

/// Awal dan akhir isi stream, serta posisi setelah `endstream`.
fn stream_range(bytes: &[u8], dict: &[u8], after_dict: usize) -> Option<(usize, usize, usize)> {
    const END: &[u8] = b"endstream";
    let mut start = skip_space(bytes, after_dict);
    if !bytes.get(start..)?.starts_with(b"stream") {
        return None;
    }
    start += b"stream".len();
    if bytes.get(start) == Some(&b'\r') {
        start += 1;
    }
    if bytes.get(start) == Some(&b'\n') {
        start += 1;
    }
    // Panjang yang tertulis hanya dipercaya jika memang diikuti penutupnya.
    if let Some(length) = get(dict, b"Length").and_then(number) {
        let end = start.saturating_add(length as usize);
        let close = skip_space(bytes, end);
        if bytes.get(close..).is_some_and(|rest| rest.starts_with(END)) {
            return Some((start, end, close + END.len()));
        }
    }
    let end = find(bytes, END, start).unwrap_or(bytes.len());
    Some((start, end, (end + END.len()).min(bytes.len())))
}

fn collect(bytes: &[u8]) -> Option<Objects> {
    let mut objects = Objects::new();
    let (mut at, mut order, mut inflated) = (0, 0, 0);
    while let Some(word) = find(bytes, b"obj", at) {
        at = word + 3;
        let Some((id, generation)) = object_id(bytes, word) else {
            continue;
        };
        let start = skip_space(bytes, at);
        // Nilai yang terpotong tidak bisa dipakai.
        let Some(end) = value_end(bytes, start) else {
            continue;
        };
        let dict = &bytes[start..end];
        let mut body = dict.to_vec();
        at = end;
        if let Some((from, to, after)) = stream_range(bytes, dict, end) {
            at = after;
            let content = &bytes[from..to];
            if get(dict, b"Encrypt").is_some() {
                return None;
            }
            if is_type(dict, b"ObjStm") {
                for (id, body) in unpack(dict, content, &mut inflated) {
                    order += 1;
                    let found = Found {
                        generation: 0,
                        body,
                        order,
                    };
                    objects.insert(id, found);
                }
                continue;
            }
            if is_type(dict, b"XRef") {
                continue;
            }
            body.extend_from_slice(b"\nstream\n");
            body.extend_from_slice(content);
            body.extend_from_slice(b"\nendstream");
        }
        order += 1;
        // Versi terakhir dari objek yang sama yang berlaku.
        let found = Found {
            generation,
            body,
            order,
        };
        objects.insert(id, found);
    }
    Some(objects)
}

/// Objek di dalam satu object stream. Yang berada setelah bagian rusak dilewati.
fn unpack(dict: &[u8], content: &[u8], inflated: &mut usize) -> Vec<(u32, Vec<u8>)> {
    let filter = get(dict, b"Filter").map(|value| {
        let text = String::from_utf8_lossy(value);
        text.trim_matches(['[', ']', ' ']).to_owned()
    });
    let mut plain = Vec::new();
    match filter.as_deref() {
        None => plain.extend_from_slice(content),
        Some("/FlateDecode") => {
            let room = MAX_INFLATED.saturating_sub(*inflated) as u64;
            // Error di tengah dibiarkan: yang sudah terbuka tetap dipakai.
            let _ = ZlibDecoder::new(content).take(room).read_to_end(&mut plain);
        }
        Some(_) => return Vec::new(),
    }
    *inflated += plain.len();
    let Some(first) = get(dict, b"First").and_then(number) else {
        return Vec::new();
    };
    let first = first as usize;
    let Some(header) = plain.get(..first) else {
        return Vec::new();
    };
    let numbers: Vec<u32> = header
        .split(|&byte| is_space(byte))
        .filter_map(number)
        .collect();
    numbers
        .as_chunks::<2>()
        .0
        .iter()
        .filter_map(|&[id, offset]| {
            let start = skip_space(&plain, first + offset as usize);
            let end = value_end(&plain, start)?;
            Some((id, plain[start..end].to_vec()))
        })
        .collect()
}

/// Halaman menurut urutan aslinya; yang tidak tercantum menyusul menurut letaknya di file.
fn page_order(objects: &Objects) -> Vec<u32> {
    let mut nodes: Vec<_> = objects
        .iter()
        .filter(|(_, found)| is_type(&found.body, b"Pages"))
        .collect();
    nodes.sort_by_key(|(_, found)| found.order);
    let is_known = |body: &[u8]| {
        get(body, b"Parent")
            .and_then(|parent| reference(parent, 0))
            .is_some_and(|(id, _)| objects.contains_key(&id))
    };
    let mut stack: Vec<u32> = nodes
        .iter()
        .rev()
        .filter(|(_, found)| !is_known(&found.body))
        .map(|(id, _)| **id)
        .collect();
    let (mut seen, mut pages) = (HashSet::new(), Vec::new());
    while let Some(id) = stack.pop() {
        let Some(found) = objects.get(&id).filter(|_| seen.insert(id)) else {
            continue;
        };
        if is_type(&found.body, b"Page") {
            pages.push(id);
        } else if let Some(kids) = get(&found.body, b"Kids") {
            let (mut ids, mut at) = (Vec::new(), 1);
            while let Some((id, after)) = reference(kids, at) {
                ids.push(id);
                at = after;
            }
            stack.extend(ids.into_iter().rev());
        }
    }
    let mut orphans: Vec<_> = objects
        .iter()
        .filter(|(id, found)| !seen.contains(id) && is_type(&found.body, b"Page"))
        .collect();
    orphans.sort_by_key(|(_, found)| found.order);
    pages.extend(orphans.into_iter().map(|(id, _)| *id));
    pages
}

fn inherited<'a>(objects: &'a Objects, page: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    let mut body = page;
    for _ in 0..MAX_DEPTH {
        let (parent, _) = reference(get(body, b"Parent")?, 0)?;
        body = &objects.get(&parent)?.body;
        if let Some(value) = get(body, key) {
            return Some(value);
        }
    }
    None
}

/// `None` jika tidak ada halaman yang selamat atau dokumennya terenkripsi.
fn rebuild(bytes: &[u8]) -> Option<Vec<u8>> {
    let objects = collect(bytes)?;
    let pages = page_order(&objects);
    if pages.is_empty() {
        return None;
    }
    let first_free = objects.keys().next_back()?.checked_add(1)?;
    let (catalog, tree) = (first_free, first_free.checked_add(1)?);
    let page_ids: Vec<u32> = (0..pages.len() as u32)
        .map(|index| tree.checked_add(index + 1))
        .collect::<Option<_>>()?;

    let mut output = b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len() + pages.len() + 2);
    let mut write = |id: u32, generation: u32, body: &[u8]| {
        offsets.push((id, generation, output.len()));
        output.extend_from_slice(format!("{id} {generation} obj\n").as_bytes());
        output.extend_from_slice(body);
        output.extend_from_slice(b"\nendobj\n");
    };
    for (id, found) in &objects {
        write(*id, found.generation, &found.body);
    }
    write(
        catalog,
        0,
        format!("<< /Type /Catalog /Pages {tree} 0 R >>").as_bytes(),
    );
    let kids: String = page_ids.iter().map(|id| format!("{id} 0 R ")).collect();
    let count = pages.len();
    write(
        tree,
        0,
        format!("<< /Type /Pages /Count {count} /Kids [ {kids}] >>").as_bytes(),
    );
    for (page, id) in pages.iter().zip(page_ids) {
        let original = &objects[page].body;
        let mut body = format!("<< /Parent {tree} 0 R").into_bytes();
        let mut add = |key: &[u8], value: &[u8]| {
            body.extend_from_slice(b" /");
            body.extend_from_slice(key);
            body.push(b' ');
            body.extend_from_slice(value);
        };
        for (key, value) in entries(original) {
            if key != b"Parent" {
                add(key, value);
            }
        }
        for key in INHERITED {
            if get(original, key).is_none() {
                match inherited(&objects, original, key) {
                    Some(value) => add(key, value),
                    None if key == b"MediaBox" => add(key, b"[0 0 595 842]"),
                    None => {}
                }
            }
        }
        body.extend_from_slice(b" >>");
        write(id, 0, &body);
    }

    let start = output.len();
    output.extend_from_slice(b"xref\n0 1\n0000000000 65535 f \n");
    for (id, generation, offset) in &offsets {
        output.extend_from_slice(format!("{id} 1\n{offset:010} {generation:05} n \n").as_bytes());
    }
    let size = tree + count as u32 + 1;
    output.extend_from_slice(
        format!("trailer\n<< /Root {catalog} 0 R /Size {size} >>\nstartxref\n{start}\n%%EOF\n")
            .as_bytes(),
    );
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CUT: &[u8] = b"%PDF-1.4\n\
        2 0 obj << /Type /Pages /Kids [5 0 R 4 0 R 9 0 R] /MediaBox [0 0 100 200] >> endobj\n\
        4 0 obj << /Type /Page /Parent 2 0 R /Contents 6 0 R /Note (a \\) >> /Type) >> endobj\n\
        6 0 obj << /Length 99 >> stream\n7 0 obj q Q\nendstream endobj\n\
        5 0 obj << /Type/Page /Parent 2 0 R /MediaBox [0 0 50 50] >> endobj\n\
        8 0 obj << /Type /Page /Parent 2 0";

    #[test]
    fn surviving_pages_keep_their_order_and_size() {
        let objects = collect(CUT).unwrap();
        // Objek palsu di dalam stream dan objek yang terpotong tidak ikut.
        assert_eq!(objects.keys().copied().collect::<Vec<_>>(), [2, 4, 5, 6]);
        assert_eq!(page_order(&objects), [5, 4]);
        let text = String::from_utf8_lossy(&rebuild(CUT).unwrap()).into_owned();
        assert!(text.contains("/Count 2 /Kids [ 9 0 R 10 0 R ]"));
        assert_eq!(text.matches("/MediaBox [0 0 100 200]").count(), 2);
        assert!(text.contains("(a \\) >> /Type)"));
    }

    #[test]
    fn hostile_input_ends_quietly() {
        let loops = b"1 0 obj << /Type /Pages /Kids [1 0 R 2 0 R] /Parent 1 0 R >> endobj \
            2 0 obj << /Type /Page /Parent 1 0 R >> endobj";
        assert!(rebuild(loops).is_some());
        for bytes in [
            &b""[..],
            b"obj",
            b"1 0 obj",
            b"1 0 obj <<",
            b"1 0 obj )",
            b"1 0 obj << /Type /ObjStm /First 4294967295 /N 1 >> stream\nx",
            b"4294967295 0 obj << /Type /Page >> endobj",
            b"3 0 obj << /Type /XRef /Encrypt 4 0 R >> stream\nendstream 5 0 obj << /Type /Page >> endobj",
        ] {
            assert!(rebuild(bytes).is_none());
        }
        let deep = [&b"1 0 obj "[..], &b"[".repeat(1 << 20)].concat();
        assert!(rebuild(&deep).is_none());
    }
}
