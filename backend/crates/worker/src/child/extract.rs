//! Membaca huruf, garis, bidang warna, dan gambar dari PDF lewat PDFium.
//!
//! Rotasi halaman sudah diratakan sebelumnya. Gambar dan garis di dalam form XObject tidak dibaca;
//! teksnya tetap terbaca.

use std::{collections::HashSet, io::Cursor, path::Path, rc::Rc};

use image::{DynamicImage, codecs::jpeg::JpegEncoder};
use pdfium_render::prelude::*;

use super::{
    Refusal, Result,
    layout::{Embedded, Fill, Glyph, Page, Picture, Rect, Rule, Style},
};

/// Garis atau bidang setipis ini dianggap garis tabel.
const THIN: f32 = 3.0;
/// Simpangan garis yang masih dianggap lurus.
const STRAIGHT: f32 = 1.0;
/// Gambar lebih kecil dari ini hanya hiasan.
const MIN_PICTURE: f32 = 8.0;
const PICTURE_DPI: f32 = 220.0;
const MAX_PICTURE_SIDE: f32 = 2400.0;
/// Bold sejati dari font; di bawah ini hanya sedikit lebih tebal.
const BOLD_WEIGHT: u32 = 600;

pub fn open(library: &Path) -> Result<Pdfium> {
    Ok(Pdfium::new(Pdfium::bind_to_library(library)?))
}

pub fn load<'a>(pdfium: &'a Pdfium, input: &Path) -> Result<PdfDocument<'a>> {
    pdfium
        .load_pdf_from_file(input, None)
        .map_err(|_| Refusal::Corrupt.into())
}

pub fn read(library: &Path, input: &Path, with_pictures: bool) -> Result<Vec<Page>> {
    let pdfium = open(library)?;
    let document = load(&pdfium, input)?;
    let mut names = Names::default();
    let mut pages = Vec::new();
    for page in document.pages().iter() {
        pages.push(read_page(&document, &page, &mut names, with_pictures)?);
    }
    Ok(pages)
}

/// Mengubah koordinat PDF (nol di kiri bawah) ke koordinat halaman (nol di kiri atas).
struct Frame {
    left: f32,
    top: f32,
}

impl Frame {
    fn point(&self, (x, y): (PdfPoints, PdfPoints)) -> (f32, f32) {
        (x.value - self.left, self.top - y.value)
    }
}

fn read_page(
    document: &PdfDocument,
    source: &PdfPage,
    names: &mut Names,
    with_pictures: bool,
) -> Result<Page> {
    let mut page = Page {
        width: source.width().value,
        height: source.height().value,
        ..Page::default()
    };
    let frame = source.boundaries().bounding().map_or(
        Frame {
            left: 0.0,
            top: page.height,
        },
        |bounds| Frame {
            left: bounds.bounds.left().value,
            top: bounds.bounds.top().value,
        },
    );
    read_glyphs(source, &frame, names, &mut page);
    for object in source.objects().iter() {
        if let Some(path) = object.as_path_object() {
            read_path(path, &frame, &mut page);
        } else if with_pictures && let Some(image) = object.as_image_object() {
            page.pictures
                .extend(read_picture(document, image, &frame, &page));
        }
    }
    page.horizontal = merge_rules(std::mem::take(&mut page.horizontal));
    page.vertical = merge_rules(std::mem::take(&mut page.vertical));
    Ok(page)
}

fn read_glyphs(source: &PdfPage, frame: &Frame, names: &mut Names, page: &mut Page) {
    let Ok(text) = source.text() else {
        return;
    };
    let plain = Style {
        size: 0.0,
        bold: false,
        italic: false,
        font: "Calibri".into(),
        color: "000000".into(),
    };
    for char in text.chars().iter() {
        let Some(c) = char.unicode_char() else {
            continue;
        };
        if c.is_whitespace() {
            page.glyphs.push(Glyph {
                text: ' ',
                x0: 0.0,
                x1: 0.0,
                base: 0.0,
                style: plain.clone(),
                turned: false,
            });
            continue;
        }
        // PDFium menandai tanda hubung di akhir baris dengan U+0002.
        let c = if c == '\u{2}' { '-' } else { c };
        if c.is_control() {
            continue;
        }
        let (Ok(bounds), Ok(origin)) = (char.loose_bounds(), char.origin()) else {
            continue;
        };
        let (x0, y0) = frame.point((bounds.left(), bounds.top()));
        let (x1, y1) = frame.point((bounds.right(), bounds.bottom()));
        let (_, base) = frame.point(origin);
        // Teks di luar halaman tidak terlihat oleh pembaca.
        if x1 < 0.0 || x0 > page.width || y1 < 0.0 || y0 > page.height {
            continue;
        }
        let raw = char.font_name();
        let (font, bold_name, italic_name) = names.font(&raw);
        let angle = char.angle_degrees().unwrap_or(0.0).rem_euclid(360.0);
        let color = char
            .fill_color()
            .map_or_else(|_| "000000".into(), |color| color.to_hex());
        page.glyphs.push(Glyph {
            text: c,
            x0,
            x1,
            base,
            style: Style {
                size: (char.scaled_font_size().value * 2.0).round().max(2.0) / 2.0,
                bold: bold_name || char.font_weight().is_some_and(is_bold),
                italic: italic_name || char.font_is_italic(),
                font,
                color: names.shared(&color),
            },
            turned: angle > 5.0 && angle < 355.0,
        });
    }
}

fn is_bold(weight: PdfFontWeight) -> bool {
    match weight {
        PdfFontWeight::Weight600
        | PdfFontWeight::Weight700Bold
        | PdfFontWeight::Weight800
        | PdfFontWeight::Weight900 => true,
        PdfFontWeight::Custom(value) => (BOLD_WEIGHT..=1000).contains(&value),
        _ => false,
    }
}

/// Nama font dan warna berulang di setiap huruf, jadi teksnya dipakai bersama.
#[derive(Default)]
struct Names(HashSet<Rc<str>>);

impl Names {
    fn shared(&mut self, text: &str) -> Rc<str> {
        if let Some(known) = self.0.get(text) {
            return known.clone();
        }
        let new: Rc<str> = text.into();
        self.0.insert(new.clone());
        new
    }

    fn font(&mut self, raw: &str) -> (Rc<str>, bool, bool) {
        let (name, bold, italic) = font_name(raw);
        (self.shared(&name), bold, italic)
    }
}

/// "ABCDEF+TimesNewRomanPS-BoldMT" menjadi "Times New Roman", bold.
fn font_name(raw: &str) -> (String, bool, bool) {
    let name = match raw.split_once('+') {
        Some((prefix, rest)) if prefix.len() == 6 => rest,
        _ => raw,
    };
    let lower = name.to_ascii_lowercase();
    let bold = lower.contains("bold") || lower.contains("black") || lower.contains("heavy");
    let italic = lower.contains("italic") || lower.contains("oblique");
    let base = name.split(['-', ',']).next().unwrap_or(name);
    let flat: String = base
        .to_ascii_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    for (start, known) in [
        ("timesnewroman", "Times New Roman"),
        ("times", "Times New Roman"),
        ("arialnarrow", "Arial Narrow"),
        ("arial", "Arial"),
        ("helvetica", "Arial"),
        ("couriernew", "Courier New"),
        ("courier", "Courier New"),
        ("calibri", "Calibri"),
        ("cambria", "Cambria"),
    ] {
        if flat.starts_with(start) {
            return (known.into(), bold, italic);
        }
    }
    let base = base
        .trim_end_matches("MT")
        .trim_end_matches("PS")
        .trim_end_matches("BoldItalic")
        .trim_end_matches("Italic")
        .trim_end_matches("Bold");
    let mut spaced = String::new();
    let mut previous = ' ';
    for c in base.chars() {
        if c.is_ascii_uppercase() && previous.is_ascii_lowercase() {
            spaced.push(' ');
        }
        spaced.push(c);
        previous = c;
    }
    let spaced = spaced.trim();
    // Font tanpa nama yang berarti, misalnya "F1" atau kosong.
    if spaced.len() < 3 {
        return ("Calibri".into(), bold, italic);
    }
    (spaced.to_owned(), bold, italic)
}

fn read_path(path: &PdfPagePathObject, frame: &Frame, page: &mut Page) {
    let Ok(matrix) = path.matrix() else {
        return;
    };
    let stroked = path.is_stroked().unwrap_or(false);
    let filled = !matches!(path.fill_mode(), Ok(PdfPathFillMode::None) | Err(_));
    let mut lines: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut curved = false;
    for segment in path.segments().transform(matrix).iter() {
        let point = frame.point(segment.point());
        match segment.segment_type() {
            PdfPathSegmentType::MoveTo => lines.push(vec![point]),
            PdfPathSegmentType::LineTo => match lines.last_mut() {
                Some(line) => line.push(point),
                None => lines.push(vec![point]),
            },
            _ => {
                curved = true;
                continue;
            }
        }
        if segment.is_close()
            && let Some(line) = lines.last_mut()
        {
            line.push(line[0]);
        }
    }
    if curved {
        return;
    }
    let color = path.fill_color().ok();
    for line in lines {
        if stroked {
            for edge in line.windows(2) {
                push_rule(page, edge[0], edge[1]);
            }
        }
        if !filled {
            continue;
        }
        let Some(area) = rectangle(&line) else {
            continue;
        };
        if area.width() < THIN || area.height() < THIN {
            let middle = ((area.x0 + area.x1) / 2.0, (area.y0 + area.y1) / 2.0);
            if area.width() > area.height() {
                push_rule(page, (area.x0, middle.1), (area.x1, middle.1));
            } else {
                push_rule(page, (middle.0, area.y0), (middle.0, area.y1));
            }
        } else if let Some(color) = color
            && color.alpha() > 200
        {
            page.fills.push(Fill {
                area,
                color: color.to_hex(),
            });
        }
    }
}

/// Kotak sejajar sumbu dari titik-titik garisnya.
fn rectangle(points: &[(f32, f32)]) -> Option<Rect> {
    if !(4..=5).contains(&points.len()) {
        return None;
    }
    let straight = points.windows(2).all(|edge| {
        (edge[0].0 - edge[1].0).abs() < STRAIGHT || (edge[0].1 - edge[1].1).abs() < STRAIGHT
    });
    let side = |pick: fn(&(f32, f32)) -> f32| {
        let values = points.iter().map(pick);
        (
            values.clone().fold(f32::MAX, f32::min),
            values.fold(f32::MIN, f32::max),
        )
    };
    let ((x0, x1), (y0, y1)) = (side(|p| p.0), side(|p| p.1));
    straight.then_some(Rect { x0, y0, x1, y1 })
}

fn push_rule(page: &mut Page, a: (f32, f32), b: (f32, f32)) {
    let (wide, tall) = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
    if tall < STRAIGHT && wide > tall {
        page.horizontal.push(Rule {
            at: (a.1 + b.1) / 2.0,
            from: a.0.min(b.0),
            to: a.0.max(b.0),
        });
    } else if wide < STRAIGHT && tall > wide {
        page.vertical.push(Rule {
            at: (a.0 + b.0) / 2.0,
            from: a.1.min(b.1),
            to: a.1.max(b.1),
        });
    }
}

/// Menyambung garis yang digambar per sel atau putus-putus, lalu membuang serpihan pendek.
fn merge_rules(mut rules: Vec<Rule>) -> Vec<Rule> {
    // Dibulatkan ke 0,5 point supaya garis yang sama bertemu di urutan.
    let key = |rule: &Rule| (rule.at * 2.0).round() as i64;
    rules.sort_by(|a, b| key(a).cmp(&key(b)).then(a.from.total_cmp(&b.from)));
    let mut merged: Vec<Rule> = Vec::new();
    for rule in rules {
        match merged.last_mut() {
            Some(last) if key(last) == key(&rule) && rule.from <= last.to + THIN => {
                last.to = last.to.max(rule.to);
            }
            _ => merged.push(rule),
        }
    }
    merged.retain(|rule| rule.to - rule.from > THIN);
    merged
}

fn read_picture(
    document: &PdfDocument,
    image: &PdfPageImageObject,
    frame: &Frame,
    page: &Page,
) -> Option<Picture> {
    let bounds = image.bounds().ok()?.to_rect();
    let (x0, y0) = frame.point((bounds.left(), bounds.top()));
    let (x1, y1) = frame.point((bounds.right(), bounds.bottom()));
    let area = Rect { x0, y0, x1, y1 };
    let outside = x1 <= 0.0 || y1 <= 0.0 || x0 >= page.width || y0 >= page.height;
    if outside || area.width() < MIN_PICTURE || area.height() < MIN_PICTURE {
        return None;
    }
    // Lebar yang cukup untuk ukuran tampilnya, tanpa melebihi piksel aslinya.
    let wanted = (area.width() / 72.0 * PICTURE_DPI).min(MAX_PICTURE_SIDE);
    let width = (image.width().ok()? as f32).min(wanted).max(1.0);
    let height = (width * area.height() / area.width()).clamp(1.0, MAX_PICTURE_SIDE);
    // Render memperhitungkan mask transparansi, tetapi mengabaikan pencerminan.
    let picture = image
        .get_processed_image_with_size(document, width as Pixels, height as Pixels)
        .ok()?;
    let matrix = image.matrix().ok()?;
    let picture = if matrix.a() < 0.0 {
        picture.fliph()
    } else {
        picture
    };
    let picture = if matrix.d() < 0.0 {
        picture.flipv()
    } else {
        picture
    };
    Some(Picture {
        area,
        image: embed(&picture)?,
    })
}

/// Disimpan terkompresi, supaya dokumen penuh foto tidak memenuhi memori.
fn embed(picture: &DynamicImage) -> Option<Embedded> {
    let transparent = picture.color().has_alpha()
        && picture
            .to_rgba8()
            .pixels()
            .any(|pixel| pixel.0[3] != u8::MAX);
    let mut bytes = Vec::new();
    let extension = if transparent {
        picture
            .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
            .ok()?;
        "png"
    } else {
        DynamicImage::ImageRgb8(picture.to_rgb8())
            .write_with_encoder(JpegEncoder::new_with_quality(&mut bytes, 88))
            .ok()?;
        "jpeg"
    };
    Some(Embedded { bytes, extension })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_names_are_readable() {
        let name = |raw| font_name(raw);
        assert_eq!(
            name("ABCDEF+TimesNewRomanPS-BoldMT"),
            ("Times New Roman".into(), true, false)
        );
        assert_eq!(name("Helvetica-Oblique"), ("Arial".into(), false, true));
        assert_eq!(
            name("BAAAAA+LiberationSans-Bold"),
            ("Liberation Sans".into(), true, false)
        );
        assert_eq!(name("F1"), ("Calibri".into(), false, false));
    }

    #[test]
    fn border_pieces_join_into_one_rule() {
        let rule = |at, from, to| Rule { at, from, to };
        let merged = merge_rules(vec![
            rule(10.0, 50.0, 100.0),
            rule(10.1, 0.0, 49.0),
            rule(10.0, 180.0, 220.0),
            rule(40.0, 0.0, 1.0),
        ]);
        let spans: Vec<_> = merged.iter().map(|rule| (rule.from, rule.to)).collect();
        assert_eq!(spans, [(0.0, 100.0), (180.0, 220.0)]);
    }
}
