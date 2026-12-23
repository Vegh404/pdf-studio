//! Menulis dan memeriksa paket OOXML (DOCX, PPTX, XLSX).

use std::{
    collections::HashSet,
    fs::File,
    io::{BufReader, BufWriter, Write},
    path::Path,
};

use quick_xml::{Reader, events::Event};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::{Result, layout::Embedded};

pub const HEADER: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
const RELATIONS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
pub const OFFICE_RELATIONS: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

pub struct Package {
    zip: ZipWriter<BufWriter<File>>,
    overrides: String,
    pictures: usize,
}

impl Package {
    pub fn create(path: &Path) -> Result<Self> {
        Ok(Self {
            zip: ZipWriter::new(BufWriter::new(File::create_new(path)?)),
            overrides: String::new(),
            pictures: 0,
        })
    }

    pub fn raw(&mut self, name: &str, content: &[u8]) -> Result<()> {
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        self.zip.start_file(name, options)?;
        self.zip.write_all(content)?;
        Ok(())
    }

    /// Bagian XML utama beserta tipe isinya.
    pub fn part(&mut self, name: &str, content_type: &str, xml: &str) -> Result<()> {
        self.overrides.push_str(&format!(
            r#"<Override PartName="/{name}" ContentType="{content_type}"/>"#
        ));
        self.raw(name, format!("{HEADER}{xml}").as_bytes())
    }

    /// Menyimpan gambar dan mengembalikan nama filenya di dalam `folder`.
    pub fn picture(&mut self, folder: &str, image: &Embedded) -> Result<String> {
        self.pictures += 1;
        let name = format!("image{}.{}", self.pictures, image.extension);
        self.raw(&format!("{folder}/{name}"), &image.bytes)?;
        Ok(name)
    }

    pub fn finish(mut self) -> Result<()> {
        let types = format!(
            r#"{HEADER}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Default Extension="jpeg" ContentType="image/jpeg"/>{}</Types>"#,
            self.overrides
        );
        self.raw("[Content_Types].xml", types.as_bytes())?;
        self.zip.finish()?.flush()?;
        Ok(())
    }
}

/// Isi file `.rels` dari pasangan (tipe singkat, tujuan); ID-nya `rId1`, `rId2`, dan seterusnya.
pub fn relations<S: AsRef<str>>(targets: &[(&str, S)]) -> String {
    let items: String = targets
        .iter()
        .zip(1..)
        .map(|((kind, target), id)| {
            let target = target.as_ref();
            format!(
                r#"<Relationship Id="rId{id}" Type="{OFFICE_RELATIONS}/{kind}" Target="{target}"/>"#
            )
        })
        .collect();
    format!(r#"{HEADER}<Relationships xmlns="{RELATIONS}">{items}</Relationships>"#)
}

/// Teks yang aman untuk isi maupun atribut XML. Karakter yang dilarang XML 1.0 dibuang.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push(c),
            '\u{fffe}' | '\u{ffff}' => {}
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// Membuka ulang paket: bagian wajib ada, setiap bagian terbaca, dan setiap XML utuh.
pub fn verify(path: &Path, required: &str) -> Result<()> {
    let mut archive = ZipArchive::new(BufReader::new(File::open(path)?))?;
    let names: HashSet<String> = archive
        .file_names()
        .map(|name| name.map(|name| name.into_owned()))
        .collect::<std::result::Result<_, _>>()?;
    for name in ["[Content_Types].xml", "_rels/.rels", required] {
        if !names.contains(name) {
            return Err(format!("bagian {name} tidak ada").into());
        }
    }
    for index in 0..archive.len() {
        let entry = archive.by_index(index)?;
        let name = entry.name()?;
        let is_xml = name.ends_with(".xml") || name.ends_with(".rels");
        drop(name);
        let mut content = BufReader::new(entry);
        if !is_xml {
            // Membaca sampai habis memeriksa checksum.
            std::io::copy(&mut content, &mut std::io::sink())?;
            continue;
        }
        let mut reader = Reader::from_reader(content);
        let mut buffer = Vec::new();
        let mut depth = 0_i64;
        loop {
            match reader.read_event_into(&mut buffer)? {
                Event::Start(_) => depth += 1,
                Event::End(_) => depth -= 1,
                Event::Eof => break,
                _ => {}
            }
            buffer.clear();
        }
        if depth != 0 {
            return Err("XML tidak lengkap".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_text_cannot_break_xml() {
        assert_eq!(
            escape("a<b> & \"c\"\u{0}\u{b}\u{ffff}\t"),
            "a&lt;b&gt; &amp; &quot;c&quot;\t"
        );
    }
}
