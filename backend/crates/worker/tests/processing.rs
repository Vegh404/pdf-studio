//! Menjalankan worker dengan qpdf asli, lalu membuka hasilnya dengan pustaka lain (lopdf).

#![allow(clippy::unwrap_used)]

mod common;

use std::{
    io::{Cursor, Read},
    time::Duration,
};

use common::*;
use image::RgbImage;
use lopdf::{Document, Object, Stream, dictionary};
use pdf_studio_core::{
    errors::ErrorParams,
    language::Language,
    models::{Job, JobFile},
    repositories,
    services::jobs,
    workers::tasks::Outcome,
};
use serde_json::json;
use sqlx::PgPool;
#[sqlx::test(migrations = "../../migrations")]
async fn merge_follows_the_requested_order(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let mixed = pdf(&[("B1", (842, 595)), ("B2", (300, 400))], None);
    let (job, ids) = lab
        .job(
            "merge",
            &[
                ("a.pdf", &numbered("A", 3)),
                ("b.pdf", &mixed),
                ("c.pdf", &numbered("C", 1)),
            ],
        )
        .await;
    let order = json!({"tool": "merge", "file_ids": [ids[1], ids[2], ids[0]]});
    let results = lab.process(&job, order).await;
    assert_eq!(results.len(), 1);
    let (file, bytes) = &results[0];
    assert_eq!(
        (file.original_name.as_str(), file.page_count),
        ("gabungan.pdf", Some(6))
    );
    let pages = read_pages(bytes);
    let found: Vec<_> = pages.iter().map(|page| page.0.as_str()).collect();
    assert_eq!(found, ["B1", "B2", "C1", "A1", "A2", "A3"]);
    // Orientasi dan ukuran asli dipertahankan.
    assert_eq!(
        [pages[0].1, pages[1].1, pages[2].1],
        [(842, 595), (300, 400), A4]
    );

    // Memproses ulang mengganti hasil lama tanpa memperpanjang masa simpan.
    let before = expiry(&lab, &job).await;
    let again = json!({"tool": "merge", "file_ids": [ids[0], ids[1], ids[2]]});
    let results = lab.process(&job, again).await;
    assert_eq!(results.len(), 1);
    assert_eq!(labels(&results[0].1), ["A1", "A2", "A3", "B1", "B2", "C1"]);
    assert_eq!(expiry(&lab, &job).await, before);
    let output = lab.root.join(job.id.to_string()).join("output");
    assert_eq!(std::fs::read_dir(output).unwrap().count(), 1);
}

async fn expiry(lab: &Lab, job: &Job) -> Vec<chrono::DateTime<chrono::Utc>> {
    sqlx::query_scalar(
        "SELECT expires_at FROM processing_jobs WHERE id = $1
         UNION SELECT expires_at FROM job_files WHERE job_id = $1",
    )
    .bind(job.id)
    .fetch_all(&lab.pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn split_supports_every_mode(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let (job, _) = lab
        .job("split", &[("laporan.pdf", &numbered("H", 12))])
        .await;
    let names = |results: &[(JobFile, Vec<u8>)]| -> Vec<String> {
        results
            .iter()
            .map(|(file, _)| file.original_name.clone())
            .collect()
    };

    let results = lab
        .process(&job, json!({"tool": "split", "by": {"mode": "every_page"}}))
        .await;
    assert_eq!(results.len(), 13);
    for (index, (file, bytes)) in results[..12].iter().enumerate() {
        assert_eq!(
            file.original_name,
            format!("laporan-halaman-{}.pdf", index + 1)
        );
        assert_eq!(labels(bytes), [format!("H{}", index + 1)]);
    }
    let (archive, bytes) = &results[12];
    assert_eq!(archive.original_name, "laporan-terpisah.zip");
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    assert_eq!(zip.len(), 12);
    let mut tenth = Vec::new();
    zip.by_name("laporan-halaman-10.pdf")
        .unwrap()
        .read_to_end(&mut tenth)
        .unwrap();
    assert_eq!(labels(&tenth), ["H10"]);

    let results = lab
        .process(
            &job,
            json!({"tool": "split", "by": {"mode": "chunks", "size": 5}}),
        )
        .await;
    assert_eq!(
        names(&results),
        [
            "laporan-halaman-1-5.pdf",
            "laporan-halaman-6-10.pdf",
            "laporan-halaman-11-12.pdf",
            "laporan-terpisah.zip"
        ]
    );
    assert_eq!(labels(&results[2].1), ["H11", "H12"]);

    let ranges = json!([{"from": 6, "to": 10}, {"from": 1, "to": 2}, {"from": 1, "to": 2}]);
    let results = lab
        .process(
            &job,
            json!({"tool": "split", "by": {"mode": "ranges", "ranges": ranges}}),
        )
        .await;
    assert_eq!(
        names(&results)[..3],
        [
            "laporan-halaman-6-10.pdf",
            "laporan-halaman-1-2.pdf",
            "laporan-halaman-1-2 (2).pdf"
        ]
    );
    assert_eq!(labels(&results[0].1), ["H6", "H7", "H8", "H9", "H10"]);

    let picks = json!([{"from": 1, "to": 1}, {"from": 3, "to": 3}, {"from": 5, "to": 8}]);
    let results = lab
        .process(
            &job,
            json!({"tool": "split", "by": {"mode": "extract", "ranges": picks}}),
        )
        .await;
    assert_eq!(results.len(), 1, "satu file tidak perlu ZIP");
    assert_eq!(labels(&results[0].1), ["H1", "H3", "H5", "H6", "H7", "H8"]);

    let beyond = json!([{"from": 10, "to": 13}]);
    let (code, message) = lab
        .failure(
            &job,
            json!({"tool": "split", "by": {"mode": "ranges", "ranges": beyond}}),
        )
        .await;
    assert_eq!(code, "PAGE_OUT_OF_RANGE");
    assert!(message.contains("12 halaman"), "{message}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn organize_reorders_rotates_deletes_and_duplicates(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let (job, _) = lab.job("organize", &[("a.pdf", &numbered("H", 5))]).await;
    let picks = json!([
        {"page": 4, "rotate": 90}, {"page": 1}, {"page": 4, "rotate": 270}, {"page": 2, "rotate": 180}
    ]);
    let results = lab
        .process(&job, json!({"tool": "organize", "pages": picks}))
        .await;
    let found: Vec<_> = read_pages(&results[0].1)
        .into_iter()
        .map(|(label, _, turned)| (label, turned))
        .collect();
    let expected = [("H4", 90), ("H1", 0), ("H4", 270), ("H2", 180)];
    assert_eq!(
        found,
        expected.map(|(label, turned)| (label.to_owned(), turned))
    );
    // Isi halaman yang dihapus tidak boleh tersisa di file hasil.
    let doc = Document::load_mem(&results[0].1).unwrap();
    let leaked = doc.objects.values().any(|object| {
        object
            .as_stream()
            .and_then(Stream::get_plain_content)
            .is_ok_and(|content| content.windows(4).any(|part| part == b"(H3)"))
    });
    assert!(!leaked);

    let (code, _) = lab
        .failure(&job, json!({"tool": "organize", "pages": [{"page": 6}]}))
        .await;
    assert_eq!(code, "PAGE_OUT_OF_RANGE");
}

#[sqlx::test(migrations = "../../migrations")]
async fn compress_shrinks_photos_and_reports_honestly(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let source = pdf(&[("Foto", A4)], Some(jpeg_picture(2400)));
    let (job, _) = lab.job("compress", &[("foto.pdf", &source)]).await;

    let mut sizes = vec![source.len()];
    for preset in ["balanced", "high"] {
        let results = lab
            .process(&job, json!({"tool": "compress", "preset": preset}))
            .await;
        let (file, bytes) = &results[0];
        assert_eq!(file.size_bytes as usize, bytes.len());
        assert_eq!(labels(bytes), ["Foto"]);
        let doc = Document::load_mem(bytes).unwrap();
        let picture = doc
            .objects
            .values()
            .filter_map(|object| object.as_stream().ok())
            .find(|stream| stream.dict.has(b"Width"))
            .unwrap();
        // Gambar hasil benar-benar bisa dibuka dan warnanya masih sama.
        let decoded = image::load_from_memory(&picture.content).unwrap().to_rgb8();
        let width = picture.dict.get(b"Width").unwrap().as_i64().unwrap();
        assert_eq!(i64::from(decoded.width()), width);
        assert!(width < 2400);
        let original = photo(2400);
        for at in [0.25, 0.5, 0.75] {
            let near = |image: &RgbImage| {
                let point = (f64::from(image.width()) * at) as u32;
                *image.get_pixel(point, point)
            };
            for (a, b) in near(&decoded).0.iter().zip(near(&original).0) {
                assert!(a.abs_diff(b) < 40, "{preset}: {a} dan {b}");
            }
        }
        sizes.push(bytes.len());
    }
    assert!(sizes[1] < sizes[0] / 2 && sizes[2] < sizes[1], "{sizes:?}");

    // Preset ringan tidak menyentuh gambar, jadi foto ini tidak mengecil dan itu dikatakan.
    let (code, _) = lab
        .failure(&job, json!({"tool": "compress", "preset": "light"}))
        .await;
    assert_eq!(code, "NOT_SMALLER");
}

#[sqlx::test(migrations = "../../migrations")]
async fn compress_handles_raw_and_masked_images(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let raw = |extra: Option<(&str, Object)>| {
        let mut dict = picture_dict(900);
        if let Some((key, value)) = extra {
            dict.set(key, value);
        }
        let mut stream = Stream::new(dict, photo(900).into_raw());
        stream.compress().unwrap();
        pdf(&[("Mentah", A4)], Some(stream))
    };
    let width_after = |bytes: &[u8]| {
        let doc = Document::load_mem(bytes).unwrap();
        doc.objects
            .values()
            .filter_map(|object| object.as_stream().ok())
            .find(|stream| stream.dict.has(b"Width"))
            .map(|stream| stream.filters().unwrap().concat())
    };
    let high = json!({"tool": "compress", "preset": "high"});

    let (job, _) = lab.job("compress", &[("a.pdf", &raw(None))]).await;
    let results = lab.process(&job, high.clone()).await;
    assert_eq!(width_after(&results[0].1).unwrap(), b"DCTDecode");

    // Color key bergantung pada nilai piksel persis, jadi gambar ini harus dibiarkan.
    let color_key: Vec<Object> = [0, 5, 0, 5, 0, 5].map(Object::from).into();
    let keyed = raw(Some(("Mask", color_key.into())));
    let (job, _) = lab.job("compress", &[("b.pdf", &keyed)]).await;
    lab.start(&job, high).await.unwrap();
    lab.processor.run_next().await.unwrap();
    for file in repositories::jobs::list_files(&lab.pool, job.id)
        .await
        .unwrap()
    {
        let path = lab
            .storage
            .locate(job.id, &file.relative_path)
            .await
            .unwrap();
        let filter = width_after(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(filter, b"FlateDecode", "{}", file.file_role);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn light_preset_packs_text_documents(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let source = numbered("Halaman-", 200);
    let (job, _) = lab.job("compress", &[("teks.pdf", &source)]).await;
    let results = lab
        .process(&job, json!({"tool": "compress", "preset": "light"}))
        .await;
    let (before, after) = (source.len(), results[0].1.len());
    assert!(after * 10 < before * 7, "{before} menjadi {after}");
    assert_eq!(labels(&results[0].1), labels(&source));
}

#[sqlx::test(migrations = "../../migrations")]
async fn bad_documents_are_named_and_can_be_replaced(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let good = numbered("A", 2);
    let corrupt = b"%PDF-1.7\n1 0 obj<<>>endobj\ntrailer<<>>\n%%EOF\n";
    let (job, ids) = lab
        .job("merge", &[("a.pdf", &good), ("b.pdf", corrupt)])
        .await;
    let order = json!({"tool": "merge", "file_ids": ids});
    let (code, message) = lab.failure(&job, order).await;
    assert_eq!(code, "CORRUPT_FILE");
    assert!(message.starts_with("File ke-2:"), "{message}");
    // Setelah gagal, file bermasalah bisa dibuang tanpa mengunggah semuanya lagi.
    jobs::remove_input(&lab.pool, &lab.storage, job.id, ids[1])
        .await
        .unwrap();

    for (password, owner) in [("rahasia", "x"), ("", "pemilik")] {
        let plain = lab.root.join("plain.pdf");
        let locked = lab.root.join("locked.pdf");
        std::fs::write(&plain, &good).unwrap();
        let status = std::process::Command::new(&lab.config.qpdf_path)
            .args(["--encrypt", password, owner, "256", "--"])
            .args([&plain, &locked])
            .status()
            .unwrap();
        assert!(status.success());
        let bytes = std::fs::read(&locked).unwrap();
        let (job, _) = lab.job("compress", &[("kunci.pdf", &bytes)]).await;
        let options = json!({"tool": "compress", "preset": "high"});
        assert_eq!(lab.failure(&job, options).await.0, "PASSWORD_PROTECTED");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn limits_stop_the_work(pool: PgPool) {
    let lab = Lab::new(pool.clone(), &[("MAX_PAGES_PER_JOB", "10")]).await;
    let (job, _) = lab.job("compress", &[("a.pdf", &numbered("A", 11))]).await;
    let light = json!({"tool": "compress", "preset": "light"});
    assert_eq!(lab.failure(&job, light).await.0, "TOO_MANY_PAGES");

    let every = json!({"tool": "split", "by": {"mode": "every_page"}});
    let lab = Lab::new(pool.clone(), &[]).await;
    let (job, _) = lab.job("split", &[("a.pdf", &numbered("A", 501))]).await;
    assert_eq!(lab.failure(&job, every.clone()).await.0, "TOO_MANY_OUTPUTS");

    // Foto yang dipakai semua halaman ikut tersalin ke setiap hasil, melampaui batas disk.
    let lab = Lab::new(pool, &[("MAX_JOB_MB", "1"), ("MAX_UPLOAD_MB", "1")]).await;
    let shared: Vec<_> = (0..60).map(|_| ("X", A4)).collect();
    let bytes = pdf(&shared, Some(jpeg_picture(700)));
    assert!(bytes.len() < 1024 * 1024);
    let (job, _) = lab.job("split", &[("a.pdf", &bytes)]).await;
    assert_eq!(lab.failure(&job, every).await.0, "OUTPUT_TOO_LARGE");
}

#[sqlx::test(migrations = "../../migrations")]
async fn cancelling_stops_the_engine(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let source = pdf(&[("Foto", A4)], Some(jpeg_picture(6000)));
    let (job, _) = lab.job("compress", &[("besar.pdf", &source)]).await;
    lab.start(&job, json!({"tool": "compress", "preset": "high"}))
        .await
        .unwrap();
    let cancel = async {
        // Menunggu sampai penyunting gambar benar-benar mulai menulis di folder kerja.
        let work = lab.root.join(job.id.to_string()).join("work");
        while std::fs::read_dir(&work).unwrap().count() == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        jobs::cancel(&lab.pool, job.id).await.unwrap();
    };
    let (outcome, ()) = tokio::join!(lab.processor.run_next(), cancel);
    assert_eq!(outcome.unwrap(), Some(Outcome::Stopped));
    lab.assert_no_leftovers(&job);
    let output = lab.root.join(job.id.to_string()).join("output");
    assert_eq!(std::fs::read_dir(output).unwrap().count(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_dead_worker_is_replaced(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let (job, _) = lab.job("split", &[("a.pdf", &numbered("H", 2))]).await;
    lab.start(&job, json!({"tool": "split", "by": {"mode": "every_page"}}))
        .await
        .unwrap();
    // Worker lain mengambil task lalu mati; lease-nya habis.
    repositories::tasks::claim(&lab.pool, "worker-mati", Duration::ZERO)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        lab.processor.run_next().await.unwrap(),
        Some(Outcome::Completed)
    );
    assert_eq!(lab.processor.run_next().await.unwrap(), None);
}

const DOCX: &[u8] = include_bytes!("fixtures/laporan.docx");
const XLSX: &[u8] = include_bytes!("fixtures/stok.xlsx");
const PPTX: &[u8] = include_bytes!("fixtures/paparan.pptx");
/// Judul, dua paragraf, tabel 3 kolom, dan satu gambar.
const REPORT: &[u8] = include_bytes!("fixtures/laporan.pdf");

fn unzip(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..archive.len())
        .map(|index| {
            let mut entry = archive.by_index(index).unwrap();
            let mut content = Vec::new();
            entry.read_to_end(&mut content).unwrap();
            (entry.name().unwrap().into_owned(), content)
        })
        .collect()
}

fn part(bytes: &[u8], name: &str) -> String {
    let found = unzip(bytes).into_iter().find(|(entry, _)| entry == name);
    String::from_utf8(found.unwrap_or_else(|| panic!("{name} tidak ada")).1).unwrap()
}

/// Isi teks XML tanpa tag, supaya kalimat yang terpecah format tetap bisa dicari.
fn plain(xml: &str) -> String {
    let mut text = String::new();
    let mut inside = false;
    for c in xml.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            c if !inside => text.push(c),
            _ => {}
        }
    }
    text
}

/// Menulis ulang paket Office dengan satu bagian diganti.
fn with_part(bytes: &[u8], name: &str, content: &str) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (entry, old) in unzip(bytes) {
        writer.start_file(&entry, options).unwrap();
        let new = if entry == name {
            content.as_bytes()
        } else {
            &old
        };
        std::io::Write::write_all(&mut writer, new).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn page_sizes(bytes: &[u8]) -> Vec<(f32, f32)> {
    let doc = Document::load_mem(bytes).unwrap();
    doc.page_iter()
        .map(|id| {
            let page = doc.get_dictionary(id).unwrap();
            let bounds = page.get(b"MediaBox").unwrap().as_array().unwrap();
            (bounds[2].as_float().unwrap(), bounds[3].as_float().unwrap())
        })
        .collect()
}

/// Teks PDF dibaca lewat konversi ke Word, yang memakai PDFium.
async fn text_of(lab: &Lab, pdf: &[u8]) -> String {
    let (job, _) = lab.job("pdf-to-docx", &[("a.pdf", pdf)]).await;
    let results = lab.process(&job, json!({"tool": "pdf-to-docx"})).await;
    plain(&part(&results[0].1, "word/document.xml"))
}

#[sqlx::test(migrations = "../../migrations")]
async fn office_documents_become_pdf(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    for (tool, name, source, pages, words) in [
        (
            "docx-to-pdf",
            "laporan.docx",
            DOCX,
            1,
            ["Rincian Cabang", "Surabaya"],
        ),
        // 37 adalah hasil rumus SUM.
        ("xlsx-to-pdf", "stok.xlsx", XLSX, 1, ["Pensil", "37"]),
        (
            "pptx-to-pdf",
            "paparan.pptx",
            PPTX,
            2,
            ["Rencana Kerja", "Anggaran"],
        ),
    ] {
        let (job, _) = lab.job(tool, &[(name, source)]).await;
        let results = lab.process(&job, json!({"tool": tool})).await;
        assert_eq!(results.len(), 1);
        let (file, bytes) = &results[0];
        assert_eq!(file.original_name, name.replace(&tool[..4], "pdf"));
        assert_eq!(file.page_count, Some(pages), "{name}");
        assert_eq!(expiry(&lab, &job).await.len(), 1);
        let text = text_of(&lab, bytes).await;
        for word in words {
            assert!(text.contains(word), "{name}: {word} tidak ada di {text}");
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn pdf_becomes_an_editable_word_document(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let (job, _) = lab.job("pdf-to-docx", &[("laporan.pdf", REPORT)]).await;
    let results = lab.process(&job, json!({"tool": "pdf-to-docx"})).await;
    let (file, bytes) = &results[0];
    assert_eq!(file.original_name, "laporan.docx");
    let document = part(bytes, "word/document.xml");
    for (tag, count) in [
        (r#"<w:pStyle w:val="Heading1"/>"#, 1),
        (r#"<w:pStyle w:val="Heading2"/>"#, 1),
        ("<w:tbl>", 1),
        ("<w:tr>", 4),
        ("<w:tc>", 12),
        ("<w:drawing>", 1),
    ] {
        assert_eq!(document.matches(tag).count(), count, "{tag}");
    }
    let text = plain(&document);
    // Kalimat ini terlipat menjadi beberapa baris di PDF.
    assert!(text.contains("sesuai rencana kerja yang telah disepakati bersama. Seluruh cabang"));
    assert!(text.contains("Penutup laporan &amp; catatan."));

    // Dibuka lagi oleh LibreOffice: isinya utuh dan tetap satu halaman.
    let (job, _) = lab.job("docx-to-pdf", &[("a.docx", bytes)]).await;
    let results = lab.process(&job, json!({"tool": "docx-to-pdf"})).await;
    assert_eq!(results[0].0.page_count, Some(1));
    assert!(text_of(&lab, &results[0].1).await.contains("2.100.000,75"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn labels_and_posters_become_valid_word_pages(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    for (size, paper) in [
        ((240, 58), r#"w:w="4800" w:h="1160""#),
        ((2384, 3370), r#"w:w="31680" w:h="31680""#),
    ] {
        let source = pdf(&[("Label alamat", size)], None);
        let (job, _) = lab.job("pdf-to-docx", &[("a.pdf", &source)]).await;
        let results = lab.process(&job, json!({"tool": "pdf-to-docx"})).await;
        let document = part(&results[0].1, "word/document.xml");
        assert!(document.contains(paper), "{document}");
        assert!(plain(&document).contains("Label alamat"));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn pdf_tables_become_spreadsheet_cells(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let (job, _) = lab.job("pdf-to-xlsx", &[("laporan.pdf", REPORT)]).await;
    let options = json!({"tool": "pdf-to-xlsx", "numbers": "auto"});
    let results = lab.process(&job, options).await;
    let (file, bytes) = &results[0];
    assert_eq!(file.original_name, "laporan.xlsx");
    let sheet = part(bytes, "xl/worksheets/sheet1.xml");
    for value in ["<v>1250000.5</v>", "<v>0.125</v>", "<v>-0.032</v>"] {
        assert!(sheet.contains(value), "{value} tidak ada di {sheet}");
    }
    let texts = plain(&part(bytes, "xl/sharedStrings.xml"));
    assert!(texts.contains("Bandung") && !texts.contains("1.250.000"));
    assert!(unzip(bytes).iter().all(|(name, _)| !name.contains("media")));

    let (job, _) = lab.job("xlsx-to-pdf", &[("a.xlsx", bytes)]).await;
    lab.process(&job, json!({"tool": "xlsx-to-pdf"})).await;

    // Teks tanpa tabel tidak dipaksakan menjadi lembar kerja.
    let (job, _) = lab
        .job("pdf-to-xlsx", &[("a.pdf", &numbered("A", 2))])
        .await;
    let failure = lab.failure(&job, json!({"tool": "pdf-to-xlsx"})).await;
    assert_eq!(failure.0, "NO_TABLES");
}

#[sqlx::test(migrations = "../../migrations")]
async fn pdf_becomes_editable_slides(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let (job, _) = lab.job("pdf-to-pptx", &[("laporan.pdf", REPORT)]).await;
    let results = lab.process(&job, json!({"tool": "pdf-to-pptx"})).await;
    let bytes = &results[0].1;
    let slide = part(bytes, "ppt/slides/slide1.xml");
    assert!(plain(&slide).contains("Laporan Triwulan"));
    assert_eq!(slide.matches("<a:tbl>").count(), 1);
    assert_eq!(slide.matches("<p:pic>").count(), 1);

    // Rotasi halaman tidak boleh membuat teksnya hilang atau tertukar arah.
    let mut turned = Document::load_mem(&pdf(&[("Mendatar", A4), ("Tegak", A4)], None)).unwrap();
    let first = turned.page_iter().next().unwrap();
    turned.get_dictionary_mut(first).unwrap().set("Rotate", 90);
    let mut rotated = Vec::new();
    turned.save_to(&mut rotated).unwrap();
    let (job, _) = lab.job("pdf-to-pptx", &[("a.pdf", &rotated)]).await;
    let results = lab.process(&job, json!({"tool": "pdf-to-pptx"})).await;
    let bytes = &results[0].1;
    assert!(plain(&part(bytes, "ppt/slides/slide1.xml")).contains("Mendatar"));

    let (job, _) = lab.job("pptx-to-pdf", &[("a.pptx", bytes)]).await;
    let results = lab.process(&job, json!({"tool": "pptx-to-pdf"})).await;
    assert_eq!(results[0].0.page_count, Some(2));
}

#[sqlx::test(migrations = "../../migrations")]
async fn scans_are_refused_instead_of_faked(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let scan = jpeg_picture(300).content;
    let (job, ids) = lab.job("image-to-pdf", &[("scan.jpg", &scan)]).await;
    let options = json!({"tool": "image-to-pdf", "file_ids": ids, "page_size": "a4"});
    let scanned = lab.process(&job, options).await.remove(0).1;
    for tool in ["pdf-to-docx", "pdf-to-xlsx", "pdf-to-pptx"] {
        let (job, _) = lab.job(tool, &[("scan.pdf", &scanned)]).await;
        let (code, message) = lab.failure(&job, json!({"tool": tool})).await;
        assert_eq!(code, "NEEDS_OCR", "{tool}");
        assert!(message.contains("OCR"));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn images_become_pages_in_the_requested_order(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let photo = jpeg_picture(200).content;
    let (wide, clear) = (
        png(400, 100, [255, 0, 0, 255]),
        png(50, 80, [0, 0, 255, 90]),
    );
    let files: [(&str, &[u8]); 3] = [("a.jpg", &photo), ("b.png", &wide), ("c.png", &clear)];
    let (job, ids) = lab.job("image-to-pdf", &files).await;
    let options = |size| json!({"tool": "image-to-pdf", "file_ids": [ids[1], ids[2], ids[0]], "page_size": size});
    let results = lab.process(&job, options("fit")).await;
    assert_eq!(results[0].0.original_name, "gambar.pdf");
    assert_eq!(
        page_sizes(&results[0].1),
        [(300.0, 75.0), (37.5, 60.0), (150.0, 150.0)]
    );
    // JPEG disisipkan apa adanya, dan transparansi PNG dipertahankan.
    let doc = Document::load_mem(&results[0].1).unwrap();
    let streams: Vec<_> = doc
        .objects
        .values()
        .filter_map(|o| o.as_stream().ok())
        .collect();
    assert!(streams.iter().any(|stream| stream.content == photo));
    assert_eq!(streams.iter().filter(|s| s.dict.has(b"SMask")).count(), 1);

    let results = lab.process(&job, options("a4")).await;
    assert_eq!(
        page_sizes(&results[0].1),
        [(842.0, 595.0), (595.0, 842.0), (595.0, 842.0)]
    );

    let broken: &[u8] = &wide[..wide.len() / 2];
    let (job, ids) = lab
        .job("image-to-pdf", &[("a.jpg", &photo), ("b.png", broken)])
        .await;
    let options = json!({"tool": "image-to-pdf", "file_ids": ids, "page_size": "fit"});
    let (code, message) = lab.failure(&job, options).await;
    assert_eq!(code, "CORRUPT_FILE");
    assert!(message.starts_with("File ke-2:"), "{message}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn pages_become_images(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let (job, _) = lab
        .job("pdf-to-image", &[("buku.pdf", &numbered("H", 4))])
        .await;
    let options = json!({
        "tool": "pdf-to-image", "format": "jpeg", "dpi": 144,
        "ranges": [{"from": 3, "to": 4}, {"from": 1, "to": 1}, {"from": 3, "to": 3}],
    });
    let results = lab.process(&job, options).await;
    let names: Vec<_> = results
        .iter()
        .map(|(file, _)| file.original_name.as_str())
        .collect();
    assert_eq!(names.len(), 4);
    for page in [1, 3, 4] {
        assert!(names.contains(&format!("buku-halaman-{page}.jpg").as_str()));
    }
    assert_eq!(names[3], "buku-gambar.zip");
    assert_eq!(unzip(&results[3].1).len(), 3);
    let picture = image::load_from_memory(&results[0].1).unwrap().to_luma8();
    assert_eq!(picture.dimensions(), (1190, 1684));
    // Labelnya benar-benar tergambar, bukan halaman kosong.
    assert!(picture.pixels().any(|pixel| pixel.0[0] < 60));

    let options = json!({"tool": "pdf-to-image", "format": "png", "dpi": 72, "ranges": [{"from": 2, "to": 2}]});
    let results = lab.process(&job, options).await;
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].0.mime_type, "image/png");

    let options = json!({"tool": "pdf-to-image", "format": "png", "dpi": 72, "ranges": [{"from": 5, "to": 5}]});
    assert_eq!(lab.failure(&job, options).await.0, "PAGE_OUT_OF_RANGE");
    let (job, _) = lab
        .job(
            "pdf-to-image",
            &[("poster.pdf", &pdf(&[("P", (4000, 4000))], None))],
        )
        .await;
    let options = json!({"tool": "pdf-to-image", "format": "png", "dpi": 300});
    assert_eq!(lab.failure(&job, options).await.0, "IMAGE_TOO_LARGE");
}

#[sqlx::test(migrations = "../../migrations")]
async fn broken_office_documents_fail_clearly(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    let broken = with_part(DOCX, "word/document.xml", "<w:document><rusak");
    let (job, _) = lab.job("docx-to-pdf", &[("rusak.docx", &broken)]).await;
    let (code, _) = lab.failure(&job, json!({"tool": "docx-to-pdf"})).await;
    assert_eq!(code, "CORRUPT_FILE");
}

/// Fixture laporan dengan gambarnya diganti tautan ke alamat lain.
fn linked_report(target: &str) -> Vec<u8> {
    const RELATIONS: &str = "word/_rels/document.xml.rels";
    let relations = part(DOCX, RELATIONS);
    let start = relations.find("media/").expect("fixture punya gambar");
    let end = start + relations[start..].find('"').unwrap();
    let linked = format!(
        "{}{target}\" TargetMode=\"External{}",
        &relations[..start],
        &relations[end..]
    );
    let document = part(DOCX, "word/document.xml").replace("r:embed=", "r:link=");
    let source = with_part(DOCX, RELATIONS, &linked);
    with_part(&source, "word/document.xml", &document)
}

/// Dokumen tidak boleh membuat server menghubungi alamat lain atau membuka file miliknya.
#[sqlx::test(migrations = "../../migrations")]
async fn office_documents_cannot_reach_outside(pool: PgPool) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let web = format!("http://{}/bocor.png", listener.local_addr().unwrap());
    let lab = Lab::new(pool, &[]).await;
    let secret = lab.root.join("rahasia.png");
    std::fs::write(&secret, png(80, 80, [0, 255, 0, 255])).unwrap();
    let path = secret
        .to_str()
        .unwrap()
        .replace('\\', "/")
        .replace(' ', "%20");
    let local = format!("file:///{}", path.trim_start_matches('/'));

    for target in [web, local] {
        let source = linked_report(&target);
        let (job, _) = lab.job("docx-to-pdf", &[("tautan.docx", &source)]).await;
        let pdf = lab
            .process(&job, json!({"tool": "docx-to-pdf"}))
            .await
            .remove(0)
            .1;
        let (job, _) = lab.job("pdf-to-image", &[("a.pdf", &pdf)]).await;
        let options = json!({"tool": "pdf-to-image", "format": "png", "dpi": 72});
        let picture = lab.process(&job, options).await.remove(0).1;
        let picture = image::load_from_memory(&picture).unwrap().to_rgb8();
        let is_secret = |pixel: &image::Rgb<u8>| pixel.0[1] > 200 && pixel.0[0] < 90;
        assert!(!picture.pixels().any(is_secret), "isi file server bocor");
    }
    assert!(
        listener.accept().is_err(),
        "LibreOffice menghubungi server luar"
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn cancelling_stops_libreoffice(pool: PgPool) {
    let lab = Lab::new(pool, &[]).await;
    // Cukup panjang supaya konversinya pasti belum selesai saat dibatalkan, juga di komputer cepat.
    let text = "<w:p><w:r><w:t>Isi laporan yang panjang.</w:t></w:r></w:p>".repeat(100_000);
    let document =
        part(DOCX, "word/document.xml").replacen("<w:body>", &format!("<w:body>{text}"), 1);
    let long = with_part(DOCX, "word/document.xml", &document);
    let (job, _) = lab.job("docx-to-pdf", &[("a.docx", &long)]).await;
    lab.start(&job, json!({"tool": "docx-to-pdf"}))
        .await
        .unwrap();
    let cancel = async {
        let work = lab.root.join(job.id.to_string()).join("work");
        while std::fs::read_dir(&work).unwrap().count() == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        tokio::time::sleep(Duration::from_millis(700)).await;
        jobs::cancel(&lab.pool, job.id).await.unwrap();
    };
    let (outcome, ()) = tokio::join!(lab.processor.run_next(), cancel);
    assert_eq!(outcome.unwrap(), Some(Outcome::Stopped));
    // Profilnya hanya bisa terhapus jika prosesnya benar-benar sudah mati.
    lab.assert_no_leftovers(&job);
}

#[sqlx::test(migrations = "../../migrations")]
async fn result_names_follow_the_language(pool: PgPool) {
    let mut lab = Lab::new(pool, &[]).await;
    lab.language = Language::En;
    let pages = numbered("H", 3);
    let repeated = json!([{"from": 1, "to": 2}, {"from": 1, "to": 2}]);
    let cases = [
        (
            json!({"tool": "split", "by": {"mode": "ranges", "ranges": repeated}}),
            vec![
                "report-page-1-2.pdf",
                "report-page-1-2 (2).pdf",
                "report-split.zip",
            ],
        ),
        (
            json!({"tool": "split", "by": {"mode": "chunks", "size": 2}}),
            vec![
                "report-page-1-2.pdf",
                "report-page-3.pdf",
                "report-split.zip",
            ],
        ),
        (
            json!({"tool": "split", "by": {"mode": "extract", "ranges": [{"from": 2, "to": 2}]}}),
            vec!["report-selected-pages.pdf"],
        ),
        (
            json!({"tool": "organize", "pages": [{"page": 2, "rotate": 0}]}),
            vec!["report-organized.pdf"],
        ),
        (
            json!({"tool": "pdf-to-image", "format": "png", "dpi": 72,
                   "ranges": [{"from": 1, "to": 2}]}),
            vec![
                "report-page-1.png",
                "report-page-2.png",
                "report-images.zip",
            ],
        ),
    ];
    for (options, expected) in cases {
        let tool = options["tool"].as_str().unwrap();
        let (job, _) = lab.job(tool, &[("report.pdf", &pages)]).await;
        let names: Vec<_> = lab
            .process(&job, options)
            .await
            .into_iter()
            .map(|(file, _)| file.original_name)
            .collect();
        assert_eq!(names, expected);
    }
    let (job, ids) = lab
        .job("merge", &[("a.pdf", &pages), ("b.pdf", &pages)])
        .await;
    let merged = lab
        .process(&job, json!({"tool": "merge", "file_ids": ids}))
        .await;
    assert_eq!(merged[0].0.original_name, "merged.pdf");
}

/// Angka di pesan disimpan terpisah supaya pesannya bisa ditampilkan dalam bahasa lain.
#[sqlx::test(migrations = "../../migrations")]
async fn failures_keep_the_numbers_in_their_message(pool: PgPool) {
    let lab = Lab::new(pool.clone(), &[]).await;
    let good = numbered("H", 2);
    let (job, ids) = lab
        .job("merge", &[("a.pdf", &good), ("b.pdf", b"%PDF-1.7 rusak")])
        .await;
    let (code, _) = lab
        .failure(&job, json!({"tool": "merge", "file_ids": ids}))
        .await;
    assert_eq!(code, "CORRUPT_FILE");
    let mut connection = pool.acquire().await.unwrap();
    let failed = repositories::jobs::lock(&mut connection, job.id)
        .await
        .unwrap();
    assert_eq!(
        failed.error_params.unwrap().0,
        ErrorParams {
            file: Some(2),
            limit: None
        }
    );
}

/// Beberapa megabyte yang mengembang menjadi belasan gigabyte jika tidak dihentikan.
fn swelling_pdf() -> Vec<u8> {
    let mut doc = Document::load_mem(&numbered("A", 1)).unwrap();
    let page = doc.page_iter().next().unwrap();
    let mut packer = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    let line = b"BT /F1 9 Tf 9 9 Td (bom) Tj ET\n".repeat(32 * 1024);
    for _ in 0..600 {
        std::io::Write::write_all(&mut packer, &line).unwrap();
    }
    let content = Stream::new(
        dictionary! { "Filter" => "FlateDecode" },
        packer.finish().unwrap(),
    );
    doc.change_page_content(page, Vec::new()).unwrap();
    let id = doc.add_object(content);
    doc.get_dictionary_mut(page).unwrap().set("Contents", id);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

#[sqlx::test(migrations = "../../migrations")]
async fn swelling_documents_are_stopped(pool: PgPool) {
    let lab = Lab::new(pool, &[("ENGINE_MEMORY_MB", "512")]).await;
    let bytes = swelling_pdf();
    assert!(bytes.len() < 4 * 1024 * 1024);
    let (job, _) = lab.job("pdf-to-docx", &[("bom.pdf", &bytes)]).await;
    let started = std::time::Instant::now();
    let failure = lab.failure(&job, json!({"tool": "pdf-to-docx"})).await;
    assert_eq!(failure.0, "TOO_COMPLEX");
    assert!(started.elapsed() < Duration::from_secs(60));
    // Worker tetap sehat untuk dokumen berikutnya.
    let (job, _) = lab.job("compress", &[("a.pdf", &numbered("A", 3))]).await;
    lab.start(&job, json!({"tool": "compress", "preset": "light"}))
        .await
        .unwrap();
    assert!(lab.processor.run_next().await.unwrap().is_some());
}
