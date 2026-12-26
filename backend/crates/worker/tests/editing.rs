//! Editor dan OCR. Posisi diperiksa dengan merender hasilnya, bukan dengan membaca perintah PDF.

#![allow(clippy::unwrap_used)]

mod common;

use std::sync::{Mutex, OnceLock};

use common::*;
use image::{DynamicImage, GrayImage, Luma, Rgb, RgbImage, codecs::jpeg::JpegEncoder};
use lopdf::{Document, Object, Stream, dictionary};
use pdf_studio_core::{
    errors::AppError,
    models::{Job, OcrReport},
    services::jobs,
};
use pdfium_render::prelude::*;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

type Box4 = [f32; 4];

fn with_page<T>(pdf: &[u8], number: i32, read: impl FnOnce(&PdfPage) -> T) -> T {
    static PDFIUM: OnceLock<Mutex<Pdfium>> = OnceLock::new();
    let pdfium = PDFIUM
        .get_or_init(|| {
            let _ = dotenvy::dotenv();
            let library = std::env::var("PDFIUM_PATH").unwrap();
            Mutex::new(Pdfium::new(Pdfium::bind_to_library(library).unwrap()))
        })
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let document = pdfium.load_pdf_from_byte_slice(pdf, None).unwrap();
    let page = document.pages().get(number - 1).unwrap();
    read(&page)
}

fn render(pdf: &[u8], number: i32, scale: f32) -> RgbImage {
    with_page(pdf, number, |page| {
        let config = PdfRenderConfig::new()
            .scale_page_by_factor(scale)
            .render_form_data(true);
        let picture = page.render_with_config(&config).unwrap();
        picture.as_image().unwrap().to_rgb8()
    })
}

fn text(pdf: &[u8], number: i32) -> String {
    with_page(pdf, number, |page| {
        // `all()` memotong teks halaman yang terputar.
        let area = PdfRect::new_from_values(-1e5, -1e5, 1e5, 1e5);
        page.text().unwrap().inside_rect(area)
    })
}

/// Titik tengah sebuah kata dalam koordinat PDF.
fn find(pdf: &[u8], word: &str) -> Option<(f32, f32)> {
    with_page(pdf, 1, |page| {
        let text = page.text().unwrap();
        let search = text.search(word, &PdfSearchOptions::new()).unwrap();
        let area = search.find_next()?.iter().next()?.bounds();
        Some((
            (area.left().value + area.right().value) / 2.0,
            (area.top().value + area.bottom().value) / 2.0,
        ))
    })
}

const SCALE: f32 = 4.0;

/// Kotak terkecil yang memuat piksel sewarna, dalam point dari kiri atas.
fn area_of(picture: &RgbImage, color: [u8; 3]) -> Option<Box4> {
    let mut found: Option<[u32; 4]> = None;
    for (x, y, pixel) in picture.enumerate_pixels() {
        if (0..3).all(|i| pixel.0[i].abs_diff(color[i]) < 12) {
            let [x0, y0, x1, y1] = found.unwrap_or([x, y, x, y]);
            found = Some([x0.min(x), y0.min(y), x1.max(x), y1.max(y)]);
        }
    }
    let [x0, y0, x1, y1] = found?;
    Some([x0, y0, x1 + 1, y1 + 1].map(|side| side as f32 / SCALE))
}

#[track_caller]
fn assert_near(found: Option<Box4>, expected: Box4, tolerance: f32, about: &str) {
    let found = found.unwrap_or_else(|| panic!("{about}: tidak terlihat"));
    let near = found
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() <= tolerance);
    assert!(near, "{about}: {found:?} seharusnya {expected:?}");
}

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 160, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const MAGENTA: [u8; 3] = [255, 0, 255];

/// Halaman dengan kotak yang tidak dimulai dari nol, resource warisan, dan isi yang membiarkan
/// skala serta `q` terbuka.
fn awkward(rotation: i64) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let tree = doc.new_object_id();
    let font = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
    });
    let content = doc.add_object(Stream::new(
        dictionary! {},
        b"q 0.5 0 0 0.5 30 30 cm 0.2 g BT /F1 40 Tf 200 200 Td (Asli) Tj ET".to_vec(),
    ));
    let kids: Vec<Object> = (0..2)
        .map(|_| {
            doc.add_object(dictionary! {
                "Type" => "Page", "Parent" => tree, "Contents" => content, "Rotate" => rotation,
                "MediaBox" => vec![10.into(), 20.into(), 410.into(), 620.into()],
                "CropBox" => vec![30.into(), 50.into(), 390.into(), 900.into()],
            })
            .into()
        })
        .collect();
    doc.set_object(
        tree,
        dictionary! {
            "Type" => "Pages", "Kids" => kids, "Count" => 2,
            "Resources" => dictionary! { "Font" => dictionary! { "F1" => font } },
        },
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => tree });
    doc.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

async fn upload_image(lab: &Lab, job: &Job, content: &[u8]) -> Result<Uuid, AppError> {
    let mut upload = lab.storage.begin_upload(job.id, 1 << 30).await.unwrap();
    upload.write(content).await.unwrap();
    let received = upload.finish().await.unwrap();
    let purpose = jobs::Purpose::EditorImage;
    let (_, file) = jobs::add_file(
        &lab.pool,
        &lab.storage,
        &lab.config,
        pdf_studio_core::services::admin::Settings::from_config(&lab.config),
        job,
        purpose,
        received,
        "ttd.png",
        None,
    )
    .await?;
    Ok(file.id)
}

fn edit(pages: Value) -> Value {
    json!({"tool": "edit", "pages": pages})
}

#[sqlx::test(migrations = "../../migrations")]
async fn objects_land_where_the_preview_showed_them(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    for rotation in [0, 90, 180, 270] {
        // Area yang terlihat: 360x570, atau terbalik jika halamannya terputar.
        let (width, height) = if rotation % 180 == 0 {
            (360.0, 570.0)
        } else {
            (570.0, 360.0)
        };
        let (job, _) = lab.job("edit", &[("surat.pdf", &awkward(rotation))]).await;
        // Kiri biru, kanan magenta: gambar yang tercermin atau terbalik akan ketahuan.
        let halves = RgbImage::from_fn(80, 40, |x, _| Rgb(if x < 40 { BLUE } else { MAGENTA }));
        let mut picture = std::io::Cursor::new(Vec::new());
        halves
            .write_to(&mut picture, image::ImageFormat::Png)
            .unwrap();
        let image = upload_image(&lab, &job, picture.get_ref()).await.unwrap();
        let objects = json!([
            {"type": "rect", "x": 40, "y": 30, "width": 60, "height": 20, "color": "#ff0000"},
            {"type": "image", "x": 200, "y": 100, "width": 80, "height": 40, "file_id": image},
            // Teks setinggi 40 pt, diputar 90 derajat pada sudut kiri atasnya.
            {"type": "text", "x": 150, "y": 200, "angle": 90, "text": "HHH", "size": 40,
             "bold": true, "color": "#00a000"},
        ]);
        let pages = json!([{"page": 1, "objects": objects}, {"page": 2}]);
        let results = lab.process(&job, edit(pages)).await;
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].0.original_name, "surat-diedit.pdf");
        assert_eq!(results[0].0.page_count, Some(2));
        let pdf = &results[0].1;

        let about = |what: &str| format!("{what}, rotasi {rotation}");
        let shown = render(pdf, 1, SCALE);
        assert_eq!(
            (shown.width() as f32 / SCALE, shown.height() as f32 / SCALE),
            (width, height)
        );
        assert_near(
            area_of(&shown, RED),
            [40.0, 30.0, 100.0, 50.0],
            0.5,
            &about("kotak"),
        );
        assert_near(
            area_of(&shown, BLUE),
            [200.0, 100.0, 240.0, 140.0],
            0.75,
            &about("biru"),
        );
        assert_near(
            area_of(&shown, MAGENTA),
            [240.0, 100.0, 280.0, 140.0],
            0.75,
            &about("magenta"),
        );
        // Huruf H Liberation Sans Bold: tinggi 0,688 em, lebar maju 0,722 em, garis dasar 0,95 em
        // dari atas. Setelah diputar 90 derajat, atas huruf menghadap ke kanan.
        let (baseline, top) = (150.0 - 38.0, 150.0 - 38.0 + 27.5);
        let right = 200.0 + 3.0 * 0.722 * 40.0;
        assert_near(
            area_of(&shown, GREEN),
            [baseline, 202.7, top, right - 2.7],
            1.0,
            &about("teks"),
        );
        assert!(text(pdf, 1).contains("HHH"), "{}", text(pdf, 1));
        assert!(text(pdf, 1).contains("Asli"));
        // Resource warisan halaman lain tidak ikut berubah.
        assert_eq!(area_of(&render(pdf, 2, SCALE), RED), None);
        assert!(!text(pdf, 2).contains("HHH"));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn cropping_turning_and_deleting_combine(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    for rotation in [0, 270] {
        let (job, _) = lab.job("edit", &[("a.pdf", &awkward(rotation))]).await;
        let pages = json!([{
            "page": 2, "rotate": 90,
            "crop": {"x": 30, "y": 20, "width": 200, "height": 100},
            "objects": [
                {"type": "rect", "x": 40, "y": 30, "width": 60, "height": 20, "color": "#ff0000"},
            ],
        }]);
        let results = lab.process(&job, edit(pages)).await;
        assert_eq!(results[0].0.page_count, Some(1));
        let shown = render(&results[0].1, 1, SCALE);
        assert_eq!((shown.width(), shown.height()), (400, 800));
        // Di dalam crop kotaknya di (10,10)-(70,30); setelah diputar x' = 100 - y, y' = x.
        assert_near(area_of(&shown, RED), [70.0, 10.0, 90.0, 70.0], 0.5, "kotak");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ink_highlight_and_opacity_look_right(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let (job, _) = lab.job("edit", &[("a.pdf", &awkward(0))]).await;
    let pages = json!([{"page": 1, "objects": [
        {"type": "rect", "x": 0, "y": 0, "width": 100, "height": 50, "color": "#ff0000"},
        {"type": "rect", "x": 50, "y": 0, "width": 100, "height": 50, "color": "#ffff00",
         "multiply": true},
        {"type": "rect", "x": 200, "y": 0, "width": 50, "height": 50, "color": "#000000",
         "opacity": 0.5},
        {"type": "ink", "strokes": [[[50, 100], [100, 100], [100, 150]], [[200, 125]]],
         "width": 10, "color": "#0000ff"},
        {"type": "ink", "strokes": [[[250, 100], [300, 150]], [[300, 100], [250, 150]]],
         "width": 10, "color": "#000000", "opacity": 0.5},
    ]}]);
    let results = lab.process(&job, edit(pages)).await;
    let shown = render(&results[0].1, 1, SCALE);
    let at = |x: f32, y: f32| shown.get_pixel((x * SCALE) as u32, (y * SCALE) as u32).0;
    assert_eq!(at(25.0, 25.0), RED);
    // Merah dikali kuning tetap merah; kertas putih dikali kuning menjadi kuning.
    assert_eq!(at(75.0, 25.0), RED);
    assert_eq!(at(125.0, 25.0), [255, 255, 0]);
    let near_half = |pixel: [u8; 3]| pixel[0].abs_diff(127) < 3;
    assert!(near_half(at(225.0, 25.0)));
    // Persilangan goresan tidak lebih gelap daripada goresannya.
    assert!(near_half(at(275.0, 125.0)) && near_half(at(260.0, 110.0)));
    // Goresan beserta titik tunggalnya, termasuk ujung bulat.
    assert_near(
        area_of(&shown, BLUE),
        [45.0, 95.0, 205.0, 155.0],
        0.5,
        "goresan",
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_used_glyphs_are_embedded_and_text_stays_searchable(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let source = numbered("H", 1);
    let (job, _) = lab.job("edit", &[("a.pdf", &source)]).await;
    let line = |font: &str, y: i32, text: &str| {
        json!({"type": "text", "x": 50, "y": y, "text": text, "size": 14, "font": font,
               "color": "#000000", "opacity": 1.0})
    };
    let objects = json!([
        line("sans", 100, "Résumé — “Rp 1.500” €"),
        line("serif", 200, "Baris satu\nBaris dua"),
        line("mono", 300, "Привет Ωμέγα"),
    ]);
    let results = lab
        .process(&job, edit(json!([{"page": 1, "objects": objects}])))
        .await;
    let found = text(&results[0].1, 1);
    for expected in [
        "Résumé — “Rp 1.500” €",
        "Baris satu",
        "Baris dua",
        "Привет Ωμέγα",
        "H1",
    ] {
        assert!(found.contains(expected), "{expected}: {found}");
    }
    // Ketiga font asli berukuran lebih dari 1 MB.
    assert!(
        results[0].1.len() < source.len() + 60_000,
        "{}",
        results[0].1.len()
    );

    // Karakter tanpa bentuk huruf ditolak, bukan diganti kotak kosong.
    for unsupported in ["漢字", "مرحبا", "😀"] {
        let objects = json!([line("sans", 100, unsupported)]);
        let (code, _) = lab
            .failure(&job, edit(json!([{"page": 1, "objects": objects}])))
            .await;
        assert_eq!(code, "UNSUPPORTED_TEXT", "{unsupported}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn form_fields_stay_visible_below_the_edits(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let mut doc = Document::load_mem(&numbered("H", 1)).unwrap();
    let page = doc.page_iter().next().unwrap();
    // Isian selebar 200x40 pt dengan tampilan hijau, digambar lewat matriks yang diperbesar.
    let look = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject", "Subtype" => "Form",
            "BBox" => vec![0.into(), 0.into(), 100.into(), 20.into()],
        },
        b"0 0.6275 0 rg 0 0 100 20 re f".to_vec(),
    ));
    let widget = doc.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx", "F" => 4,
        "T" => Object::string_literal("nama"),
        "Rect" => vec![100.into(), 642.into(), 300.into(), 682.into()],
        "AP" => dictionary! { "N" => look },
    });
    doc.get_dictionary_mut(page)
        .unwrap()
        .set("Annots", vec![widget.into()]);
    let mut source = Vec::new();
    doc.save_to(&mut source).unwrap();

    let (job, _) = lab.job("edit", &[("a.pdf", &source)]).await;
    let cover = json!([
        {"type": "rect", "x": 100, "y": 160, "width": 50, "height": 40, "color": "#ff0000"},
    ]);
    let results = lab
        .process(&job, edit(json!([{"page": 1, "objects": cover}])))
        .await;
    let shown = render(&results[0].1, 1, SCALE);
    assert_near(
        area_of(&shown, RED),
        [100.0, 160.0, 150.0, 200.0],
        0.5,
        "penutup",
    );
    assert_near(
        area_of(&shown, GREEN),
        [150.0, 160.0, 300.0, 200.0],
        0.5,
        "isian",
    );
}

/// Kolom formulir dengan tampilan `look`, di 100,160 sampai 300,200 pada ruang tampilan.
fn with_field(look: Stream, value: &str) -> Vec<u8> {
    let mut doc = Document::load_mem(&numbered("H", 1)).unwrap();
    let page = doc.page_iter().next().unwrap();
    let look = doc.add_object(look);
    let parent = doc.add_object(dictionary! {
        "FT" => "Tx", "T" => Object::string_literal("nama"), "V" => Object::string_literal(value),
    });
    let widget = doc.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "F" => 4, "Parent" => parent,
        "Rect" => vec![100.into(), 642.into(), 300.into(), 682.into()],
        "AP" => dictionary! { "N" => look },
    });
    let page = doc.get_dictionary_mut(page).unwrap();
    page.set("Annots", vec![widget.into()]);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

fn fields_left(pdf: &[u8]) -> usize {
    let doc = Document::load_mem(pdf).unwrap();
    let page = doc.page_iter().next().unwrap();
    let page = doc.get_dictionary(page).unwrap();
    page.get_deref(b"Annots", &doc)
        .and_then(Object::as_array)
        .map_or(0, Vec::len)
}

#[sqlx::test(migrations = "../../migrations")]
async fn filled_form_fields_never_lose_their_value(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let small = json!([{"type": "rect", "x": 10, "y": 10, "width": 5, "height": 5,
        "color": "#ff0000"}]);
    let bounds = || vec![0.into(), 0.into(), 200.into(), 40.into()];

    // Sebagian aplikasi tidak menulis /Subtype pada tampilannya.
    let untyped = Stream::new(
        dictionary! { "BBox" => bounds() },
        b"0 0.6275 0 rg 0 0 200 40 re f BT () Tj ET".to_vec(),
    );
    let (job, _) = lab
        .job("edit", &[("a.pdf", &with_field(untyped, "isi"))])
        .await;
    let results = lab
        .process(&job, edit(json!([{"page": 1, "objects": small}])))
        .await;
    assert_eq!(fields_left(&results[0].1), 0);
    assert_near(
        area_of(&render(&results[0].1, 1, SCALE), GREEN),
        [100.0, 160.0, 300.0, 200.0],
        0.5,
        "isian",
    );

    // Tampilan tanpa teks: nilainya digambar sendiri oleh pembaca PDF, jadi kolomnya dipertahankan.
    for (value, left) in [("isi", 1), ("", 0)] {
        let empty = Stream::new(
            dictionary! { "Type" => "XObject", "Subtype" => "Form", "BBox" => bounds() },
            b"/Tx BMC EMC".to_vec(),
        );
        let (job, _) = lab
            .job("edit", &[("a.pdf", &with_field(empty, value))])
            .await;
        let results = lab
            .process(&job, edit(json!([{"page": 1, "objects": small}])))
            .await;
        assert_eq!(fields_left(&results[0].1), left, "{value:?}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn upright_notes_stay_upright_on_turned_pages(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let mut doc = Document::load_mem(&numbered("H", 1)).unwrap();
    let page = doc.page_iter().next().unwrap();
    let look = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject", "Subtype" => "Form",
            "BBox" => vec![0.into(), 0.into(), 40.into(), 100.into()],
        },
        b"0 0.6275 0 rg 0 0 40 100 re f".to_vec(),
    ));
    let note = doc.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Text", "F" => 28,
        "Rect" => vec![200.into(), 300.into(), 240.into(), 400.into()],
        "AP" => dictionary! { "N" => look },
    });
    let page = doc.get_dictionary_mut(page).unwrap();
    page.set("Annots", vec![note.into()]);
    page.set("Rotate", 90);
    let mut source = Vec::new();
    doc.save_to(&mut source).unwrap();
    let (job, _) = lab.job("edit", &[("a.pdf", &source)]).await;
    let small = json!([{"type": "rect", "x": 10, "y": 10, "width": 5, "height": 5,
        "color": "#ff0000"}]);
    let results = lab
        .process(&job, edit(json!([{"page": 1, "objects": small}])))
        .await;
    // Sudut kiri atasnya (200, 400) tampil di (400, 200) setelah halaman diputar 90 derajat.
    assert_near(
        area_of(&render(&results[0].1, 1, SCALE), GREEN),
        [400.0, 200.0, 440.0, 300.0],
        0.5,
        "catatan",
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_page_listed_twice_is_edited_once(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let mut doc = Document::load_mem(&numbered("H", 1)).unwrap();
    let page = doc.page_iter().next().unwrap();
    let tree = doc.catalog().unwrap().get(b"Pages").unwrap();
    let tree = tree.as_reference().unwrap();
    let tree = doc.get_dictionary_mut(tree).unwrap();
    tree.set("Kids", vec![page.into(), page.into()]);
    tree.set("Count", 2);
    let mut source = Vec::new();
    doc.save_to(&mut source).unwrap();
    let (job, _) = lab.job("edit", &[("a.pdf", &source)]).await;
    let mark = json!([{"type": "rect", "x": 100, "y": 100, "width": 50, "height": 50,
        "color": "#ff0000"}]);
    let results = lab
        .process(
            &job,
            edit(json!([{"page": 1, "objects": mark}, {"page": 2}])),
        )
        .await;
    assert!(area_of(&render(&results[0].1, 1, SCALE), RED).is_some());
    assert!(area_of(&render(&results[0].1, 2, SCALE), RED).is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn signing_marking_and_numbering_use_the_same_engine(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    for (tool, name) in [
        ("sign", "surat-ditandatangani.pdf"),
        ("watermark", "surat-watermark.pdf"),
        ("page-numbers", "surat-bernomor.pdf"),
    ] {
        let (job, _) = lab.job(tool, &[("surat.pdf", &numbered("H", 2))]).await;
        let object = if tool == "sign" {
            let id = upload_image(&lab, &job, &png(4, 4, [255, 0, 0, 255]))
                .await
                .unwrap();
            json!({"type": "image", "x": 20, "y": 30, "width": 40, "height": 40, "file_id": id})
        } else {
            json!({"type": "text", "x": 20, "y": 30, "text": "HHH", "size": 40, "color": "#ff0000"})
        };
        let pages = json!([{"page": 1}, {"page": 2, "objects": [object]}]);
        let results = lab
            .process(&job, json!({"tool": tool, "pages": pages}))
            .await;
        assert_eq!(results[0].0.original_name, name);
        assert_eq!(results[0].0.page_count, Some(2));
        assert!(area_of(&render(&results[0].1, 1, SCALE), RED).is_none());
        assert!(area_of(&render(&results[0].1, 2, SCALE), RED).is_some());
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn invalid_edits_are_refused(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let (job, _) = lab.job("edit", &[("a.pdf", &numbered("H", 2))]).await;
    let (code, _) = lab.failure(&job, edit(json!([{"page": 3}]))).await;
    assert_eq!(code, "PAGE_OUT_OF_RANGE");
    // Gambar milik job lain tidak bisa dipakai.
    let (other, _) = lab.job("edit", &[("b.pdf", &numbered("B", 1))]).await;
    let foreign = upload_image(&lab, &other, &png(4, 4, [0, 0, 0, 255]))
        .await
        .unwrap();
    let objects = json!([
        {"type": "image", "x": 0, "y": 0, "width": 10, "height": 10, "file_id": foreign},
    ]);
    let refused = lab
        .start(&job, edit(json!([{"page": 1, "objects": objects}])))
        .await;
    assert!(refused.is_err());
    // Hanya editor yang menerima gambar tambahan.
    let (merge, _) = lab.job("merge", &[]).await;
    assert!(
        upload_image(&lab, &merge, &png(4, 4, [0, 0, 0, 255]))
            .await
            .is_err()
    );
}

const LINES: [&str; 14] = [
    "SURAT KETERANGAN",
    "Yang bertanda tangan di bawah ini menerangkan bahwa",
    "seluruh dokumen telah diperiksa oleh petugas kantor.",
    "Pemeriksaan dilakukan pada hari Senin pukul sembilan",
    "dan dihadiri oleh perwakilan dari setiap bagian.",
    "Semua berkas disimpan di lemari arsip lantai dua.",
    "The meeting was attended by several visitors from",
    "another office who asked about the new schedule.",
    "Barang yang diterima sesuai dengan daftar pesanan",
    "dan tidak ditemukan kerusakan pada kemasannya.",
    "Pembayaran dilakukan paling lambat tanggal lima",
    "setiap bulan melalui rekening perusahaan.",
    "Demikian surat ini dibuat untuk digunakan",
    "sebagaimana mestinya oleh pihak yang berkepentingan.",
];
const DPI: f32 = 200.0;

/// Halaman A4 berisi `LINES` sebagai teks digital.
fn letter() -> Vec<u8> {
    let mut doc = Document::load_mem(&numbered("H", 1)).unwrap();
    let page = doc.page_iter().next().unwrap();
    let mut content = String::from("BT /F1 14 Tf 24 TL 90 720 Td ");
    for line in LINES {
        content.push_str(&format!("({line}) Tj T* "));
    }
    content.push_str("ET");
    let content = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
    doc.get_dictionary_mut(page)
        .unwrap()
        .set("Contents", content);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

fn printed(pdf: &[u8]) -> GrayImage {
    DynamicImage::ImageRgb8(render(pdf, 1, DPI / 72.0)).into_luma8()
}

/// Memutar searah jarum jam dengan kanvas yang diperbesar.
fn turned(page: &GrayImage, degrees: f32) -> GrayImage {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (w, h) = (page.width() as f32, page.height() as f32);
    let width = (w * cos.abs() + h * sin.abs()).round();
    let height = (w * sin.abs() + h * cos.abs()).round();
    GrayImage::from_fn(width as u32, height as u32, |x, y| {
        let (dx, dy) = (x as f32 + 0.5 - width / 2.0, y as f32 + 0.5 - height / 2.0);
        let sx = dx * cos + dy * sin + w / 2.0;
        let sy = dy * cos - dx * sin + h / 2.0;
        if sx < 0.0 || sy < 0.0 || sx >= w || sy >= h {
            return Luma([250]);
        }
        *page.get_pixel(sx as u32, sy as u32)
    })
}

/// PDF yang setiap halamannya hanya berupa gambar, dengan `/Rotate` yang diminta.
fn scan(pages: &[(&GrayImage, i64)]) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let tree = doc.new_object_id();
    let mut kids: Vec<Object> = Vec::new();
    for (picture, rotation) in pages {
        let (width, height) = picture.dimensions();
        let mut jpeg = Vec::new();
        picture
            .write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, 85))
            .unwrap();
        let image = doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject", "Subtype" => "Image", "Width" => i64::from(width),
                "Height" => i64::from(height), "ColorSpace" => "DeviceGray",
                "BitsPerComponent" => 8, "Filter" => "DCTDecode",
            },
            jpeg,
        ));
        let (w, h) = (width as f32 * 72.0 / DPI, height as f32 * 72.0 / DPI);
        let content = format!("{w} 0 0 {h} 0 0 cm /Im1 Do");
        let content = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
        kids.push(
            doc.add_object(dictionary! {
                "Type" => "Page", "Parent" => tree, "Contents" => content, "Rotate" => *rotation,
                "MediaBox" => vec![0.into(), 0.into(), w.into(), h.into()],
                "Resources" => dictionary! { "XObject" => dictionary! { "Im1" => image } },
            })
            .into(),
        );
    }
    let count = kids.len() as i64;
    doc.set_object(
        tree,
        dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count },
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => tree });
    doc.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

async fn report(lab: &Lab, job: &Job) -> OcrReport {
    let report: Value = sqlx::query_scalar(
        "SELECT report FROM job_tasks WHERE job_id = $1 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(job.id)
    .fetch_one(&lab.pool)
    .await
    .unwrap();
    serde_json::from_value(report).unwrap()
}

/// Bagian kata asli yang ditemukan di teks hasil.
fn recall(found: &str) -> f32 {
    let words: Vec<_> = LINES.iter().flat_map(|line| line.split(' ')).collect();
    let hits = words.iter().filter(|word| found.contains(**word)).count();
    hits as f32 / words.len() as f32
}

fn ocr() -> Value {
    json!({"tool": "ocr", "languages": ["ind", "eng"]})
}

/// Tilt adalah kemiringan gambar; rotation adalah `/Rotate` halamannya.
async fn check_scan(lab: &Lab, tilt: f32, rotation: i64) {
    let about = format!("miring {tilt}, rotasi {rotation}");
    let original = letter();
    let page = printed(&original);
    let picture = turned(&page, tilt);
    let source = scan(&[(&picture, rotation)]);
    let (job, _) = lab.job("ocr", &[("scan.pdf", &source)]).await;
    let results = lab.process(&job, ocr()).await;
    let names: Vec<_> = results
        .iter()
        .map(|(file, _)| file.original_name.as_str())
        .collect();
    assert_eq!(names, ["scan-ocr.pdf", "scan-ocr.txt"]);
    let (pdf, plain) = (
        &results[0].1,
        String::from_utf8(results[1].1.clone()).unwrap(),
    );
    assert!(recall(&plain) > 0.9, "{about}: {plain}");
    assert!(recall(&text(pdf, 1)) > 0.9, "{about}: {}", text(pdf, 1));

    // Setiap kata harus berada tepat di atas gambarnya, supaya blok teks di pembaca PDF pas.
    let (sin, cos) = tilt.to_radians().sin_cos();
    let to_points = 72.0 / DPI;
    let center = |image: &GrayImage| {
        (
            image.width() as f32 * to_points / 2.0,
            image.height() as f32 * to_points / 2.0,
        )
    };
    let ((ox, oy), (cx, cy)) = (center(&page), center(&picture));
    for word in ["KETERANGAN", "kantor", "visitors", "mestinya"] {
        let (x, y) = find(&original, word).unwrap();
        // Dari pusat halaman dengan y ke bawah, diputar, lalu kembali ke koordinat PDF.
        let (dx, dy) = (x - ox, (842.0 - y) - oy);
        let expected = (
            cx + dx * cos - dy * sin,
            cy * 2.0 - (cy + dx * sin + dy * cos),
        );
        let found = find(pdf, word).unwrap_or_else(|| panic!("{about}: {word} tidak ada"));
        let distance = (found.0 - expected.0).hypot(found.1 - expected.1);
        assert!(
            distance < 7.0,
            "{about}: {word} di {found:?}, seharusnya {expected:?}"
        );
    }

    // Tampilan halaman tidak boleh berubah.
    assert_eq!(render(pdf, 1, 1.0), render(&source, 1, 1.0), "{about}");
    let report = report(lab, &job).await;
    assert_eq!(
        (report.pages, report.empty.len(), report.kept.len()),
        (1, 0, 0)
    );
    assert!(report.confidence.unwrap() > 80, "{about}: {report:?}");
    let tilted = (tilt % 90.0).abs() > 1.0;
    assert_eq!(report.straightened.len(), usize::from(tilted), "{about}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn straight_and_tilted_scans_become_searchable(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    for (tilt, rotation) in [(0.0, 0), (8.0, 0), (-13.0, 0)] {
        check_scan(&lab, tilt, rotation).await;
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn turned_scans_become_searchable(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    // Gambar terputar tanpa /Rotate, lalu gambar terputar yang ditegakkan oleh /Rotate.
    for (tilt, rotation) in [(90.0, 0), (180.0, 0), (270.0, 90), (95.0, 270)] {
        check_scan(&lab, tilt, rotation).await;
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn mixed_documents_report_each_page_honestly(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let page = printed(&letter());
    let blank = GrayImage::from_pixel(page.width(), page.height(), Luma([244]));
    let mut doc = Document::load_mem(&scan(&[(&page, 0), (&blank, 0), (&page, 0)])).unwrap();
    // Halaman terakhir diganti teks asli di halaman yang terputar.
    let last = doc.page_iter().last().unwrap();
    let font = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
    });
    let content = b"BT /F1 20 Tf 50 750 Td (Teks digital yang sudah ada) Tj ET".to_vec();
    let content = doc.add_object(Stream::new(dictionary! {}, content));
    let dict = doc.get_dictionary_mut(last).unwrap();
    dict.set("Contents", content);
    dict.set("Rotate", 90);
    dict.set(
        "Resources",
        dictionary! { "Font" => dictionary! { "F1" => font } },
    );
    let mut source = Vec::new();
    doc.save_to(&mut source).unwrap();

    let (job, _) = lab.job("ocr", &[("campur.pdf", &source)]).await;
    let results = lab.process(&job, ocr()).await;
    assert_eq!(results[0].0.page_count, Some(3));
    let found = report(&lab, &job).await;
    assert_eq!(
        (found.pages, &found.empty[..], &found.kept[..]),
        (3, &[2][..], &[3][..])
    );
    // Teks yang sudah ada tidak digandakan.
    assert_eq!(text(&results[0].1, 3).matches("digital").count(), 1);
    let plain = String::from_utf8(results[1].1.clone()).unwrap();
    let order = [
        "=== Halaman 1 ===",
        "KETERANGAN",
        "=== Halaman 2 ===",
        "=== Halaman 3 ===",
        "Teks digital yang sudah ada",
    ];
    let places: Vec<_> = order.iter().map(|part| plain.find(part).unwrap()).collect();
    assert!(places.is_sorted(), "{plain}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn unreadable_documents_fail_clearly(pool: PgPool) {
    let lab = Lab::new(pool, &[("OCR_MAX_PAGES", "2")]).await;
    let blank = GrayImage::from_pixel(1200, 1600, Luma([250]));
    let (job, _) = lab
        .job("ocr", &[("kosong.pdf", &scan(&[(&blank, 0)]))])
        .await;
    assert_eq!(lab.failure(&job, ocr()).await.0, "NO_TEXT_FOUND");

    let digital = numbered("Dokumen digital halaman ", 1);
    let (job, _) = lab.job("ocr", &[("digital.pdf", &digital)]).await;
    assert_eq!(lab.failure(&job, ocr()).await.0, "ALREADY_HAS_TEXT");
    let unknown = json!({"tool": "ocr", "languages": ["xyz"]});
    assert_eq!(lab.failure(&job, unknown).await.0, "LANGUAGE_UNAVAILABLE");

    let (job, _) = lab.job("ocr", &[("panjang.pdf", &numbered("H", 3))]).await;
    assert_eq!(lab.failure(&job, ocr()).await.0, "TOO_MANY_PAGES");
}

#[sqlx::test(migrations = "../../migrations")]
async fn photos_and_small_scans_are_read(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let page = printed(&letter());
    // Setara 100 dpi, tanpa informasi resolusi.
    let small = image::imageops::thumbnail(&page, page.width() / 2, page.height() / 2);
    let mut jpeg = Vec::new();
    small
        .write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, 80))
        .unwrap();
    let (job, _) = lab.job("ocr", &[("foto.jpg", &jpeg)]).await;
    let results = lab.process(&job, ocr()).await;
    let plain = String::from_utf8(results[1].1.clone()).unwrap();
    assert!(recall(&plain) > 0.85, "{plain}");
}
