//! Menempelkan lapisan baru di atas halaman PDF yang sudah ada.
//!
//! Posisi dihitung dalam ruang tampilan: nol di kiri atas halaman seperti yang terlihat pembaca,
//! setelah crop dan rotasi. `View::matrix` memindahkannya ke koordinat PDF.

use std::fmt::Write;

use lopdf::{Dictionary, Document, Object, ObjectId, Stream, content::Content, dictionary};

use super::Result;

/// Kedalaman pohon halaman; dokumen rusak bisa berputar-putar.
const MAX_DEPTH: usize = 32;
const MAX_CONTENT: usize = 256 * 1024 * 1024;
const LETTER: [f32; 4] = [0.0, 0.0, 612.0, 792.0];
const NAME: &str = "PdfStudio";

/// Matriks `[a b c d e f]` dengan aturan PDF: `x' = ax + cy + e`, `y' = bx + dy + f`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix(pub [f32; 6]);

impl Matrix {
    pub fn translate(x: f32, y: f32) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, x, y])
    }

    pub fn scale(x: f32, y: f32) -> Self {
        Self([x, 0.0, 0.0, y, 0.0, 0.0])
    }

    /// Searah jarum jam pada ruang dengan sumbu y ke bawah.
    pub fn rotate(degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Self([cos, sin, -sin, cos, 0.0, 0.0])
    }

    /// Menerapkan `self` lebih dulu, lalu `next`.
    pub fn then(self, next: Self) -> Self {
        let ([a, b, c, d, e, f], [p, q, r, s, t, u]) = (self.0, next.0);
        Self([
            a * p + b * r,
            a * q + b * s,
            c * p + d * r,
            c * q + d * s,
            e * p + f * r + t,
            e * q + f * s + u,
        ])
    }

    pub fn apply(self, (x, y): (f32, f32)) -> (f32, f32) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }

    /// Kotak terkecil `[kiri, bawah, kanan, atas]` yang memuat area setelah dipindahkan.
    pub fn bounds(self, [x0, y0, x1, y1]: [f32; 4]) -> [f32; 4] {
        let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|point| self.apply(point));
        let xs = corners.map(|corner| corner.0);
        let ys = corners.map(|corner| corner.1);
        let (min, max) = (
            |values: [f32; 4]| values.into_iter().fold(f32::MAX, f32::min),
            |values: [f32; 4]| values.into_iter().fold(f32::MIN, f32::max),
        );
        [min(xs), min(ys), max(xs), max(ys)]
    }

    pub fn operator(self) -> String {
        let [a, b, c, d, e, f] = self.0;
        format!("{a:.6} {b:.6} {c:.6} {d:.6} {e:.4} {f:.4} cm\n")
    }

    fn object(self) -> Object {
        self.0
            .iter()
            .map(|value| Object::Real((*value).into()))
            .collect::<Vec<_>>()
            .into()
    }
}

/// Halaman seperti yang terlihat pembaca.
#[derive(Debug, Clone, Copy)]
pub struct View {
    pub width: f32,
    pub height: f32,
    /// Dari ruang tampilan ke koordinat PDF.
    pub matrix: Matrix,
}

impl View {
    pub fn of(document: &Document, page: ObjectId) -> Self {
        let media = inherited(document, page, b"MediaBox")
            .and_then(|value| rectangle(document, value))
            .unwrap_or(LETTER);
        let visible = inherited(document, page, b"CropBox")
            .and_then(|value| rectangle(document, value))
            .and_then(|crop| intersect(crop, media))
            .unwrap_or(media);
        let unit = document
            .get_dictionary(page)
            .and_then(|page| page.get_deref(b"UserUnit", document))
            .and_then(Object::as_float)
            .ok()
            .filter(|unit| *unit > 0.0)
            .unwrap_or(1.0);
        Self::new(visible, Self::rotation(document, page), unit)
    }

    fn rotation(document: &Document, page: ObjectId) -> i64 {
        inherited(document, page, b"Rotate")
            .and_then(|value| value.as_float().ok())
            .map_or(0, |degrees| (degrees as i64).rem_euclid(360))
    }

    fn new([x0, y0, x1, y1]: [f32; 4], rotation: i64, unit: f32) -> Self {
        let (w, h) = (x1 - x0, y1 - y0);
        let (width, height, matrix) = match rotation {
            90 => (h, w, [0.0, 1.0, 1.0, 0.0, x0, y0]),
            180 => (w, h, [-1.0, 0.0, 0.0, 1.0, x1, y0]),
            270 => (h, w, [0.0, -1.0, -1.0, 0.0, x1, y1]),
            _ => (w, h, [1.0, 0.0, 0.0, -1.0, x0, y1]),
        };
        Self {
            width: width * unit,
            height: height * unit,
            matrix: Matrix::scale(1.0 / unit, 1.0 / unit).then(Matrix(matrix)),
        }
    }
}

/// Atribut halaman bisa diwarisi dari node induknya.
fn inherited<'a>(document: &'a Document, page: ObjectId, key: &[u8]) -> Option<&'a Object> {
    ancestor(document, document.get_dictionary(page).ok()?, key)
}

fn ancestor<'a>(
    document: &'a Document,
    mut dict: &'a Dictionary,
    key: &[u8],
) -> Option<&'a Object> {
    for _ in 0..MAX_DEPTH {
        if let Ok(found) = dict.get_deref(key, document) {
            return Some(found);
        }
        dict = dict.get_deref(b"Parent", document).ok()?.as_dict().ok()?;
    }
    None
}

fn numbers<const N: usize>(document: &Document, value: &Object) -> Option<[f32; N]> {
    let values: Vec<f32> = value
        .as_array()
        .ok()?
        .iter()
        .filter_map(|value| document.dereference(value).ok()?.1.as_float().ok())
        .collect();
    values.try_into().ok()
}

fn rectangle(document: &Document, value: &Object) -> Option<[f32; 4]> {
    let [a, b, c, d] = numbers(document, value)?;
    let area = [a.min(c), b.min(d), a.max(c), b.max(d)];
    (area[2] - area[0] > 0.0 && area[3] - area[1] > 0.0).then_some(area)
}

fn intersect(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 4]> {
    let both = [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ];
    (both[2] > both[0] && both[3] > both[1]).then_some(both)
}

/// Menempelkan `content` sebagai satu form, terpisah dari keadaan grafis isi halaman lama.
pub fn attach(
    document: &mut Document,
    page: ObjectId,
    area: [f32; 4],
    matrix: Matrix,
    resources: Dictionary,
    content: Vec<u8>,
) -> Result<()> {
    let mut form = Stream::new(
        dictionary! {
            "Type" => "XObject", "Subtype" => "Form",
            "BBox" => area.iter().map(|side| Object::Real((*side).into())).collect::<Vec<_>>(),
            "Matrix" => matrix.object(), "Resources" => resources,
        },
        content,
    );
    form.compress()?;
    let form = document.add_object(form);
    let name = register(document, page, form)?;
    append(document, page, format!("/{name} Do\n"))
}

/// Mendaftarkan XObject di resource halaman dengan nama yang belum terpakai.
fn register(document: &mut Document, page: ObjectId, object: ObjectId) -> Result<String> {
    // Resource yang diwarisi atau dipakai bersama disalin, supaya halaman lain tidak berubah.
    let mut resources = inherited(document, page, b"Resources")
        .and_then(|value| value.as_dict().ok())
        .cloned()
        .unwrap_or_default();
    let mut objects = resources
        .get_deref(b"XObject", document)
        .and_then(Object::as_dict)
        .cloned()
        .unwrap_or_default();
    let name = (1..)
        .map(|number| format!("{NAME}{number}"))
        .find(|name| !objects.has(name.as_bytes()))
        .ok_or("nama resource")?;
    objects.set(name.as_bytes(), object);
    resources.set("XObject", objects);
    document
        .get_dictionary_mut(page)?
        .set("Resources", resources);
    Ok(name)
}

/// Menambah perintah gambar setelah isi lama, dengan keadaan grafis yang dikembalikan ke awal.
fn append(document: &mut Document, page: ObjectId, drawing: String) -> Result<()> {
    let content = document.get_page_content_with_limit(page, MAX_CONTENT)?;
    let (before, after) = unbalanced(&content);
    let before = document.add_object(Stream::new(dictionary! {}, "q\n".repeat(before + 1).into()));
    let after = format!("\n{}{drawing}", "Q\n".repeat(after + 1));
    let after = document.add_object(Stream::new(dictionary! {}, after.into_bytes()));
    let mut parts: Vec<Object> = vec![before.into()];
    parts.extend(
        document
            .get_page_contents(page)
            .into_iter()
            .map(Object::from),
    );
    parts.push(after.into());
    document.get_dictionary_mut(page)?.set("Contents", parts);
    Ok(())
}

/// Jumlah `q` yang kurang di awal dan `Q` yang kurang di akhir isi halaman.
fn unbalanced(content: &[u8]) -> (usize, usize) {
    let Ok(content) = Content::decode(content) else {
        return (0, 0);
    };
    let (mut depth, mut lowest) = (0_i64, 0_i64);
    for operation in &content.operations {
        match operation.operator.as_str() {
            "q" => depth += 1,
            "Q" => depth -= 1,
            _ => {}
        }
        lowest = lowest.min(depth);
    }
    (-lowest as usize, (depth - lowest) as usize)
}

/// Memindahkan tampilan isian formulir dan komentar ke isi halaman.
///
/// Pembaca PDF selalu menggambar anotasi di atas isi halaman, sehingga tanpa ini objek editor
/// bisa tertutup olehnya. Tautan tidak punya tampilan, jadi tetap berfungsi.
pub fn flatten_annotations(document: &mut Document, page: ObjectId) -> Result<()> {
    let Some(annotations) = document
        .get_dictionary(page)?
        .get_deref(b"Annots", document)
        .and_then(Object::as_array)
        .cloned()
        .ok()
    else {
        return Ok(());
    };
    let rotation = View::rotation(document, page);
    let (mut kept, mut drawing) = (Vec::new(), String::new());
    for annotation in annotations {
        match appearance(document, &annotation, rotation) {
            Some((form, matrix)) => {
                // Sebagian aplikasi tidak menulis jenisnya, dan `Do` mengabaikan stream seperti itu.
                let dict = &mut document.get_object_mut(form)?.as_stream_mut()?.dict;
                dict.set("Type", "XObject");
                dict.set("Subtype", "Form");
                let name = register(document, page, form)?;
                write!(drawing, "q\n{}/{name} Do\nQ\n", matrix.operator())?;
            }
            None => kept.push(annotation),
        }
    }
    if !drawing.is_empty() {
        append(document, page, drawing)?;
    }
    document.get_dictionary_mut(page)?.set("Annots", kept);
    Ok(())
}

/// Bentuk yang sedang ditampilkan sebuah anotasi beserta posisinya (ISO 32000, 12.5.5).
fn appearance(
    document: &Document,
    annotation: &Object,
    rotation: i64,
) -> Option<(ObjectId, Matrix)> {
    const HIDDEN: i64 = 1 << 1;
    const NO_ROTATE: i64 = 1 << 4;
    const NO_VIEW: i64 = 1 << 5;
    let dict = document.dereference(annotation).ok()?.1.as_dict().ok()?;
    let flags = dict
        .get_deref(b"F", document)
        .and_then(Object::as_i64)
        .unwrap_or(0);
    if flags & (HIDDEN | NO_VIEW) != 0 {
        return None;
    }
    let states = dict
        .get_deref(b"AP", document)
        .ok()?
        .as_dict()
        .ok()?
        .get(b"N")
        .ok()?;
    let (id, shown) = document.dereference(states).ok()?;
    let (id, form) = match shown {
        Object::Stream(form) => (id?, form),
        Object::Dictionary(options) => {
            let state = dict.get_deref(b"AS", document).ok()?.as_name().ok()?;
            let (id, form) = document.dereference(options.get(state).ok()?).ok()?;
            (id?, form.as_stream().ok()?)
        }
        _ => return None,
    };
    if has_value(document, dict) && !shows_text(form) {
        return None;
    }
    let target = rectangle(document, dict.get_deref(b"Rect", document).ok()?)?;
    let area = rectangle(document, form.dict.get_deref(b"BBox", document).ok()?)?;
    let own = form
        .dict
        .get_deref(b"Matrix", document)
        .ok()
        .and_then(|value| numbers(document, value))
        .map_or(Matrix::scale(1.0, 1.0), Matrix);
    let [x0, y0, x1, y1] = own.bounds(area);
    if x1 - x0 <= 0.0 || y1 - y0 <= 0.0 {
        return None;
    }
    let fit = Matrix::translate(-x0, -y0)
        .then(Matrix::scale(
            (target[2] - target[0]) / (x1 - x0),
            (target[3] - target[1]) / (y1 - y0),
        ))
        .then(Matrix::translate(target[0], target[1]));
    if flags & NO_ROTATE == 0 {
        return Some((id, fit));
    }
    // Catatan tempel tetap tegak: diputar balik dengan sudut kiri atas sebagai poros.
    let upright = Matrix::translate(-target[0], -target[3])
        .then(Matrix::rotate(rotation as f32))
        .then(Matrix::translate(target[0], target[3]));
    Some((id, fit.then(upright)))
}

/// Kolom teks atau pilihan yang sudah terisi.
fn has_value(document: &Document, widget: &Dictionary) -> bool {
    let kind = ancestor(document, widget, b"FT").and_then(|kind| kind.as_name().ok());
    matches!(kind, Some(b"Tx" | b"Ch"))
        && match ancestor(document, widget, b"V") {
            Some(Object::String(value, _)) => !matches!(value.as_slice(), b"" | b"\xfe\xff"),
            Some(Object::Array(values)) => !values.is_empty(),
            Some(Object::Stream(_)) => true,
            _ => false,
        }
}

/// Tampilan kolom yang terisi bisa saja kosong karena pembuatnya mengandalkan pembaca PDF untuk
/// menggambar nilainya. Kolom seperti itu dibiarkan hidup supaya isinya tidak hilang.
fn shows_text(form: &Stream) -> bool {
    let content = form
        .get_plain_content_with_limit(MAX_CONTENT)
        .ok()
        .and_then(|content| Content::decode(&content).ok());
    content.is_none_or(|content| {
        content
            .operations
            .iter()
            .any(|step| matches!(step.operator.as_str(), "Tj" | "TJ" | "'" | "\"" | "Do"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_corners_map_to_the_right_pdf_corners() {
        // Kotak 200x100 yang tidak dimulai dari nol.
        let area = [10.0, 20.0, 210.0, 120.0];
        for (rotation, size, top_left, bottom_right) in [
            (0, (200.0, 100.0), (10.0, 120.0), (210.0, 20.0)),
            (90, (100.0, 200.0), (10.0, 20.0), (210.0, 120.0)),
            (180, (200.0, 100.0), (210.0, 20.0), (10.0, 120.0)),
            (270, (100.0, 200.0), (210.0, 120.0), (10.0, 20.0)),
        ] {
            let view = View::new(area, rotation, 1.0);
            assert_eq!((view.width, view.height), size, "{rotation}");
            assert_eq!(view.matrix.apply((0.0, 0.0)), top_left, "{rotation}");
            assert_eq!(view.matrix.apply(size), bottom_right, "{rotation}");
        }
        let doubled = View::new(area, 0, 2.0);
        assert_eq!((doubled.width, doubled.height), (400.0, 200.0));
        assert_eq!(doubled.matrix.apply((400.0, 200.0)), (210.0, 20.0));
    }

    #[test]
    fn broken_graphics_state_is_repaired() {
        assert_eq!(unbalanced(b"q 1 0 0 1 5 5 cm Q"), (0, 0));
        assert_eq!(unbalanced(b"q q 1 w Q"), (0, 1));
        assert_eq!(unbalanced(b"Q Q q 1 w"), (2, 1));
    }
}
