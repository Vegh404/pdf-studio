//! Menjalankan worker dengan mesin asli di folder sementara.

#![allow(clippy::unwrap_used, dead_code)]

use std::{
    io::Cursor,
    path::{Path, PathBuf},
};

use image::{RgbImage, codecs::jpeg::JpegEncoder};
use lopdf::{Document, Object, Stream, dictionary};
use pdf_studio_core::{
    config::Config,
    errors::AppError,
    language::Language,
    models::{Job, JobFile},
    processing::options::ProcessOptions,
    repositories,
    services::jobs,
    storage::JobStorage,
    workers::tasks::Outcome,
};
use pdf_studio_worker::{Processor, engine::Engine};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

pub const A4: (i64, i64) = (595, 842);

/// Setiap halaman berisi label unik, supaya urutannya bisa dibaca kembali dari hasil.
pub fn pdf(pages: &[(&str, (i64, i64))], picture: Option<Stream>) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let tree = doc.new_object_id();
    let font = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
    });
    let mut resources = dictionary! { "Font" => dictionary! { "F1" => font } };
    let mut draw = "";
    if let Some(picture) = picture {
        let picture = doc.add_object(picture);
        resources.set("XObject", dictionary! { "Im1" => picture });
        draw = "q 500 0 0 500 40 100 cm /Im1 Do Q ";
    }
    let resources = doc.add_object(resources);
    let kids: Vec<Object> = pages
        .iter()
        .map(|(label, (width, height))| {
            let text = format!("{draw}BT /F1 24 Tf 40 40 Td ({label}) Tj ET");
            let content = doc.add_object(Stream::new(dictionary! {}, text.into_bytes()));
            doc.add_object(dictionary! {
                "Type" => "Page", "Parent" => tree, "Resources" => resources, "Contents" => content,
                "MediaBox" => vec![0.into(), 0.into(), (*width).into(), (*height).into()],
            })
            .into()
        })
        .collect();
    let count = kids.len() as i64;
    doc.objects.insert(
        tree,
        dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }.into(),
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => tree });
    doc.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

pub fn numbered(prefix: &str, count: usize) -> Vec<u8> {
    let labels: Vec<_> = (1..=count).map(|n| format!("{prefix}{n}")).collect();
    let pages: Vec<_> = labels.iter().map(|label| (label.as_str(), A4)).collect();
    pdf(&pages, None)
}

/// Gambar bertekstur, supaya ukurannya realistis seperti foto.
pub fn photo(side: u32) -> RgbImage {
    let mut seed = 7_u32;
    RgbImage::from_fn(side, side, |x, y| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let noise = (seed >> 27) as u8;
        image::Rgb([
            (x * 200 / side) as u8 + noise,
            (y * 200 / side) as u8,
            90 + noise,
        ])
    })
}

pub fn picture_dict(side: u32) -> lopdf::Dictionary {
    dictionary! {
        "Type" => "XObject", "Subtype" => "Image", "Width" => i64::from(side),
        "Height" => i64::from(side), "ColorSpace" => "DeviceRGB", "BitsPerComponent" => 8,
    }
}

pub fn jpeg_picture(side: u32) -> Stream {
    let mut content = Vec::new();
    photo(side)
        .write_with_encoder(JpegEncoder::new_with_quality(&mut content, 95))
        .unwrap();
    let mut dict = picture_dict(side);
    dict.set("Filter", "DCTDecode");
    Stream::new(dict, content)
}

/// Label, ukuran, dan rotasi setiap halaman.
pub fn read_pages(bytes: &[u8]) -> Vec<(String, (i64, i64), i64)> {
    let doc = Document::load_mem(bytes).unwrap();
    doc.page_iter()
        .map(|id| {
            let content = doc.get_page_content(id);
            let text = String::from_utf8_lossy(&content);
            let label = text
                .split_once(") Tj")
                .unwrap()
                .0
                .rsplit_once('(')
                .unwrap()
                .1;
            let page = doc.get_dictionary(id).unwrap();
            let bounds = page
                .get_deref(b"MediaBox", &doc)
                .unwrap()
                .as_array()
                .unwrap();
            let size = (bounds[2].as_i64().unwrap(), bounds[3].as_i64().unwrap());
            let turned = page.get(b"Rotate").and_then(Object::as_i64).unwrap_or(0);
            (label.to_owned(), size, turned)
        })
        .collect()
}

pub fn labels(bytes: &[u8]) -> Vec<String> {
    read_pages(bytes).into_iter().map(|page| page.0).collect()
}

pub struct Lab {
    pub pool: PgPool,
    pub storage: JobStorage,
    pub config: Config,
    pub processor: Processor,
    pub root: PathBuf,
    pub language: Language,
}

impl Drop for Lab {
    fn drop(&mut self) {
        // Hanya folder acak yang dibuat test ini.
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

impl Lab {
    pub async fn new(pool: PgPool, overrides: &[(&str, &str)]) -> Self {
        let _ = dotenvy::dotenv();
        let root =
            std::env::temp_dir().join(format!("pdf studio {:08x}", Uuid::new_v4().as_fields().0));
        let config = Config::from_lookup(|key| {
            if let Some((_, value)) = overrides.iter().find(|(name, _)| *name == key) {
                return Some((*value).into());
            }
            match key {
                "DATABASE_URL" => Some("postgres://unused".into()),
                "STORAGE_ROOT" => Some(root.display().to_string()),
                "QPDF_PATH" | "SOFFICE_PATH" | "PDFIUM_PATH" | "TESSERACT_PATH"
                | "TESSDATA_PATH" => std::env::var(key).ok(),
                _ => None,
            }
        })
        .unwrap();
        let storage = JobStorage::new(root.clone());
        storage.prepare().await.unwrap();
        let engine = Engine::new(&config, Path::new(env!("CARGO_BIN_EXE_pdf-studio-worker")));
        Self {
            processor: Processor::new(pool.clone(), storage.clone(), engine, &config),
            pool,
            storage,
            config,
            root,
            language: Language::Id,
        }
    }

    pub async fn job(&self, tool: &str, files: &[(&str, &[u8])]) -> (Job, Vec<Uuid>) {
        let (job, _) = jobs::create(&self.pool, &self.storage, tool).await.unwrap();
        let mut ids = Vec::new();
        for (name, content) in files {
            let mut upload = self.storage.begin_upload(job.id, 1 << 30).await.unwrap();
            upload.write(content).await.unwrap();
            let received = upload.finish().await.unwrap();
            let (_, file) = jobs::add_file(
                &self.pool,
                &self.storage,
                &self.config,
                pdf_studio_core::services::admin::Settings::from_config(&self.config),
                &job,
                jobs::Purpose::Input,
                received,
                name,
                None,
            )
            .await
            .unwrap();
            ids.push(file.id);
        }
        (job, ids)
    }

    pub async fn start(&self, job: &Job, options: Value) -> Result<Job, AppError> {
        let options: ProcessOptions = serde_json::from_value(options).unwrap();
        jobs::start(
            &self.pool,
            &self.storage,
            &self.config,
            job.id,
            &options,
            self.language,
        )
        .await
    }

    /// Memproses sampai selesai dan mengembalikan hasil beserta isinya.
    pub async fn process(&self, job: &Job, options: Value) -> Vec<(JobFile, Vec<u8>)> {
        self.start(job, options).await.unwrap();
        let outcome = self.processor.run_next().await.unwrap();
        assert_eq!(
            (outcome, self.error(job).await),
            (Some(Outcome::Completed), None)
        );
        self.assert_no_leftovers(job);
        let mut results = Vec::new();
        for file in repositories::jobs::list_files(&self.pool, job.id)
            .await
            .unwrap()
        {
            if file.file_role != "input" {
                let path = self
                    .storage
                    .locate(job.id, &file.relative_path)
                    .await
                    .unwrap();
                results.push((file, std::fs::read(path).unwrap()));
            }
        }
        // list_files mengurutkan arsip lebih dulu; hasil biasa lebih enak diperiksa di depan.
        results.sort_by_key(|(file, _)| file.file_role == "archive");
        results
    }

    pub async fn failure(&self, job: &Job, options: Value) -> (String, String) {
        self.start(job, options).await.unwrap();
        let outcome = self.processor.run_next().await.unwrap();
        assert_eq!(outcome, Some(Outcome::Failed));
        self.assert_no_leftovers(job);
        let files = repositories::jobs::list_files(&self.pool, job.id)
            .await
            .unwrap();
        assert!(files.iter().all(|file| file.file_role == "input"));
        self.error(job).await.unwrap()
    }

    pub async fn error(&self, job: &Job) -> Option<(String, String)> {
        let mut connection = self.pool.acquire().await.unwrap();
        let job = repositories::jobs::lock(&mut connection, job.id)
            .await
            .unwrap();
        job.error_code.zip(job.error_message)
    }

    #[track_caller]
    pub fn assert_no_leftovers(&self, job: &Job) {
        let work = self.root.join(job.id.to_string()).join("work");
        let left: Vec<_> = std::fs::read_dir(work).unwrap().collect();
        assert!(left.is_empty(), "file perantara tertinggal: {left:?}");
    }
}

pub fn png(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(width, height, image::Rgba(color))
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}
