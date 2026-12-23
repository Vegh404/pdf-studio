//! Menyiapkan halaman untuk OCR dan menempelkan teks hasilnya ke dokumen asli.

use std::{ffi::OsString, fs::File, io::BufWriter, path::Path};

use image::{GrayImage, Luma, codecs::png::PngEncoder, imageops};
use lopdf::{Document, Object};
use pdfium_render::prelude::*;

use super::{
    Result, extract,
    stamp::{self, Matrix, View},
};

/// Resolusi yang disarankan Tesseract.
const DPI: f32 = 300.0;
const MAX_PIXELS: f32 = 40_000_000.0;
/// Di atas ini halaman sudah memiliki lapisan teks sendiri.
const ENOUGH_TEXT: usize = 200;
/// Halaman yang sebagian besar berupa gambar dianggap scan walaupun ada sedikit teks, misalnya
/// tanda aplikasi pemindai di tepi bawah.
const MOSTLY_PICTURE: f32 = 0.5;
const SOME_TEXT: usize = 10;

/// Selisih terang antara tinta dan kertas agar halaman tidak dianggap kosong.
const MIN_CONTRAST: u8 = 40;
/// Bagian halaman yang harus lebih gelap dari kertas; kira-kira setitik huruf.
const MIN_INK: f64 = 0.000_03;

const MAX_SKEW: f32 = 15.0;
/// Tesseract sendiri menangani kemiringan yang lebih kecil.
const MIN_SKEW: f32 = 0.4;
const SKEW_SIDE: u32 = 1000;
const MAX_SKEW_POINTS: usize = 60_000;
/// Pelurusan harus jelas lebih baik daripada membiarkannya.
const SKEW_GAIN: f64 = 1.15;

/// `<pustaka pdfium> <halaman> <input> <gambar> <teks>`
///
/// Mencetak `text`, `blank`, atau `scan` diikuti ukuran hasil render, ukuran gambar setelah
/// diluruskan, dan sudutnya.
pub fn prepare(args: &[OsString]) -> Result<()> {
    let [library, number, input, picture, text] = args else {
        return Err("argumen tidak lengkap".into());
    };
    let pdfium = extract::open(Path::new(library))?;
    let document = extract::load(&pdfium, Path::new(input))?;
    let number: i32 = number.to_str().ok_or("halaman")?.parse()?;
    let page = document.pages().get(number - 1)?;
    let existing = page_text(&page);
    let letters = existing.chars().filter(|c| !c.is_whitespace()).count();
    if letters >= ENOUGH_TEXT || (letters >= SOME_TEXT && picture_coverage(&page) < MOSTLY_PICTURE)
    {
        std::fs::write(text, existing)?;
        println!("text");
        return Ok(());
    }

    let (width, height) = (page.width().value, page.height().value);
    let scale = (DPI / 72.0).min((MAX_PIXELS / (width * height)).sqrt());
    let config = PdfRenderConfig::new()
        .scale_page_by_factor(scale)
        .render_form_data(true);
    let image = page.render_with_config(&config)?.as_image()?.into_luma8();
    if is_blank(&image) {
        println!("blank");
        return Ok(());
    }
    let (width, height) = image.dimensions();
    let angle = skew(&image);
    let image = if angle == 0.0 {
        image
    } else {
        straighten(&image, angle)
    };
    let file = BufWriter::new(File::create_new(picture)?);
    image.write_with_encoder(PngEncoder::new(file))?;
    println!(
        "scan {width} {height} {} {} {angle}",
        image.width(),
        image.height()
    );
    Ok(())
}

/// `PdfPageText::all` memotong teks memakai ukuran halaman setelah diputar, sehingga sebagian teks
/// halaman ber-`/Rotate` hilang.
fn page_text(page: &PdfPage) -> String {
    const EVERYWHERE: f32 = 100_000.0;
    let area = PdfRect::new_from_values(-EVERYWHERE, -EVERYWHERE, EVERYWHERE, EVERYWHERE);
    page.text()
        .map(|text| text.inside_rect(area))
        .unwrap_or_default()
}

fn picture_coverage(page: &PdfPage) -> f32 {
    let covered: f32 = page
        .objects()
        .iter()
        .filter(|object| object.as_image_object().is_some())
        .filter_map(|object| object.bounds().ok())
        .map(|area| (area.width().value * area.height().value).abs())
        .sum();
    covered / (page.width().value * page.height().value).max(1.0)
}

fn histogram(image: &GrayImage) -> [u64; 256] {
    let mut counts = [0; 256];
    for pixel in image.as_raw() {
        counts[usize::from(*pixel)] += 1;
    }
    counts
}

/// Terang kertas: nilai tengah seluruh piksel.
fn paper(counts: &[u64; 256]) -> u8 {
    let half = counts.iter().sum::<u64>() / 2;
    let mut seen = 0;
    for (value, count) in (0_u8..=255).zip(counts) {
        seen += count;
        if seen > half {
            return value;
        }
    }
    255
}

fn is_blank(image: &GrayImage) -> bool {
    let counts = histogram(image);
    let paper = paper(&counts);
    let differs: u64 = (0_u8..=255)
        .zip(counts)
        .filter(|(value, _)| value.abs_diff(paper) >= MIN_CONTRAST)
        .map(|(_, count)| count)
        .sum();
    (differs as f64) < image.as_raw().len() as f64 * MIN_INK
}

/// Sudut yang harus diputar searah jarum jam supaya baris teks mendatar atau tegak lurus.
///
/// Baris yang lurus menumpuk piksel gelap di sedikit baris proyeksi, sehingga jumlah kuadratnya
/// paling besar. Proyeksi ke dua arah dihitung karena halamannya bisa terputar 90 derajat.
fn skew(image: &GrayImage) -> f32 {
    let longest = image.width().max(image.height());
    let ratio = (SKEW_SIDE as f32 / longest as f32).min(1.0);
    let side = |length: u32| ((length as f32 * ratio) as u32).max(1);
    let small = imageops::thumbnail(image, side(image.width()), side(image.height()));
    let paper = paper(&histogram(&small));
    let dark: Vec<(f32, f32)> = small
        .enumerate_pixels()
        .filter(|(_, _, pixel)| paper.saturating_sub(pixel.0[0]) >= MIN_CONTRAST)
        .map(|(x, y, _)| (x as f32, y as f32))
        .collect();
    if dark.len() < 100 {
        return 0.0;
    }
    let step = dark.len().div_ceil(MAX_SKEW_POINTS);
    let dark: Vec<_> = dark.into_iter().step_by(step).collect();
    let best_of = |angles: &mut dyn Iterator<Item = f32>, start: (f32, f64)| {
        angles.fold(start, |best, angle| {
            let score = alignment(&dark, angle);
            if score > best.1 { (angle, score) } else { best }
        })
    };
    let still = alignment(&dark, 0.0);
    let coarse = (MAX_SKEW * 2.0) as i16;
    let best = best_of(
        &mut (-coarse..=coarse).map(|half| f32::from(half) / 2.0),
        (0.0, still),
    );
    let (angle, score) = best_of(
        &mut (-5_i16..=5).map(|tenth| best.0 + f32::from(tenth) / 10.0),
        best,
    );
    if angle.abs() < MIN_SKEW || score < still * SKEW_GAIN {
        return 0.0;
    }
    angle
}

fn alignment(points: &[(f32, f32)], degrees: f32) -> f64 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let reach = SKEW_SIDE as f32 * 1.5;
    let size = reach as usize * 2 + 1;
    let (mut rows, mut columns) = (vec![0_u32; size], vec![0_u32; size]);
    for (x, y) in points {
        rows[(x * sin + y * cos + reach) as usize] += 1;
        columns[(x * cos - y * sin + reach) as usize] += 1;
    }
    let sum = |bins: Vec<u32>| bins.iter().map(|n| f64::from(*n).powi(2)).sum::<f64>();
    sum(rows).max(sum(columns))
}

/// Memutar searah jarum jam. Kanvasnya diperbesar supaya tidak ada tepi yang terpotong.
fn straighten(image: &GrayImage, degrees: f32) -> GrayImage {
    let (w, h) = (image.width() as f32, image.height() as f32);
    let (sin, cos) = degrees.to_radians().sin_cos();
    let width = (w * cos.abs() + h * sin.abs()).ceil() as u32;
    let height = (w * sin.abs() + h * cos.abs()).ceil() as u32;
    let paper = paper(&histogram(image));
    let (cx, cy) = (width as f32 / 2.0, height as f32 / 2.0);
    let at = |x: i64, y: i64| {
        let inside =
            x >= 0 && y >= 0 && x < i64::from(image.width()) && y < i64::from(image.height());
        f32::from(if inside {
            image.get_pixel(x as u32, y as u32).0[0]
        } else {
            paper
        })
    };
    GrayImage::from_fn(width, height, |x, y| {
        let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
        let sx = dx * cos + dy * sin + w / 2.0 - 0.5;
        let sy = -dx * sin + dy * cos + h / 2.0 - 0.5;
        let (left, top) = (sx.floor(), sy.floor());
        let (fx, fy) = (sx - left, sy - top);
        let (left, top) = (left as i64, top as i64);
        let upper = at(left, top) * (1.0 - fx) + at(left + 1, top) * fx;
        let lower = at(left, top + 1) * (1.0 - fx) + at(left + 1, top + 1) * fx;
        Luma([(upper * (1.0 - fy) + lower * fy).round() as u8])
    })
}

/// `<input> <daftar> <output>`. Setiap baris daftar berisi nomor halaman, lima angka dari
/// `prepare`, dan path PDF teks dari Tesseract.
pub fn merge(args: &[OsString]) -> Result<()> {
    let [input, list, output] = args else {
        return Err("argumen tidak lengkap".into());
    };
    let mut document = Document::load(input)?;
    let pages = document.get_pages();
    for line in std::fs::read_to_string(list)?.lines() {
        let parts: Vec<_> = line.splitn(7, ' ').collect();
        let [number, rw, rh, dw, dh, angle, path] = parts[..] else {
            return Err("daftar tidak lengkap".into());
        };
        let page = *pages.get(&number.parse()?).ok_or("halaman tidak ada")?;
        let mut size = [0.0_f32; 5];
        for (target, value) in size.iter_mut().zip([rw, rh, dw, dh, angle]) {
            *target = value.parse()?;
        }
        add_text(&mut document, page, size, Path::new(path))?;
    }
    document.save(Path::new(output))?;
    Ok(())
}

fn add_text(
    document: &mut Document,
    page: lopdf::ObjectId,
    [rw, rh, dw, dh, angle]: [f32; 5],
    path: &Path,
) -> Result<()> {
    let mut layer = Document::load(path)?;
    layer.renumber_objects_with(document.max_id + 1);
    let source = layer.page_iter().next().ok_or("PDF teks kosong")?;
    let text = View::of(&layer, source);
    let content = layer.get_page_content_with_limit(source, 64 * 1024 * 1024)?;
    let resources = layer
        .get_dictionary(source)?
        .get_deref(b"Resources", &layer)
        .and_then(Object::as_dict)
        .cloned()
        .unwrap_or_default();
    document.max_id = layer.max_id;
    document.objects.extend(layer.objects);

    let view = View::of(document, page);
    // PDF teks (y ke atas) -> gambar yang diluruskan -> hasil render -> halaman.
    let matrix = Matrix::translate(0.0, -text.height)
        .then(Matrix::scale(dw / text.width, -dh / text.height))
        .then(Matrix::translate(-dw / 2.0, -dh / 2.0))
        .then(Matrix::rotate(-angle))
        .then(Matrix::translate(rw / 2.0, rh / 2.0))
        .then(Matrix::scale(view.width / rw, view.height / rh))
        .then(view.matrix);
    let area = [0.0, 0.0, text.width, text.height];
    stamp::attach(document, page, area, matrix, resources, content)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Baris-baris panjang seperti teks, diputar searah jarum jam.
    fn lines(degrees: f32) -> GrayImage {
        let page = GrayImage::from_fn(1240, 1754, |x, y| {
            let margin = !(150..1090).contains(&x) || !(200..1500).contains(&y);
            Luma([if margin || y % 40 > 14 || x % 17 > 12 {
                245
            } else {
                30
            }])
        });
        straighten(&page, degrees)
    }

    #[test]
    fn skew_is_measured_in_the_correct_direction() {
        assert_eq!(skew(&lines(0.0)), 0.0);
        for tilt in [-12.0, -3.0, 5.0, 14.0] {
            let found = skew(&lines(tilt));
            assert!((found + tilt).abs() < 0.3, "{tilt}: {found}");
        }
        // Halaman terputar 90 derajat yang juga miring.
        let turned = skew(&imageops::rotate90(&lines(6.0)));
        assert!((turned + 6.0).abs() < 0.3, "{turned}");
    }

    #[test]
    fn blank_pages_are_recognized() {
        let mut page = GrayImage::from_pixel(2480, 3508, Luma([238]));
        for x in 0..2480 {
            page.put_pixel(x, 700, Luma([225]));
        }
        assert!(is_blank(&page));
        // Satu kata pendek sudah cukup untuk tidak dianggap kosong.
        for (x, y) in (300..340).flat_map(|x| (300..310).map(move |y| (x, y))) {
            page.put_pixel(x, y, Luma([40]));
        }
        assert!(!is_blank(&page));
    }
}
