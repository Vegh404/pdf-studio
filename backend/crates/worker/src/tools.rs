//! Alur tiap tool: periksa input, susun, verifikasi hasil, lalu serahkan untuk didaftarkan.

use std::{
    collections::HashSet,
    fs::File,
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

use futures_util::{StreamExt, TryStreamExt, stream};
use pdf_studio_core::{
    errors::AppError,
    formats::FileFormat,
    language::Language,
    models::OcrReport,
    processing::{
        edit::{PageEdit, image_ids},
        options::{
            CompressPreset, ImageFormat, MAX_OUTPUT_FILES, PagePick, PageRange, PageSize, Password,
            ProcessOptions, SplitBy,
        },
    },
    repositories::{
        jobs,
        tasks::{TaskRow, set_progress, set_report},
    },
    storage::JobStorage,
    workers::tasks::Output,
};
use sqlx::PgPool;
use tokio::io::AsyncReadExt;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::{
    Limits,
    engine::{Geometry, OfficeKind, Prepared, Recognized, Run},
};

const PDF: &str = "application/pdf";
const PARALLEL_CHECKS: usize = 4;
/// Menyisakan ruang untuk keterangan halaman di batas 255 karakter nama file.
const MAX_STEM_CHARS: usize = 150;

pub struct Work<'a> {
    pub pool: &'a PgPool,
    pub storage: &'a JobStorage,
    pub run: Run<'a>,
    pub limits: Limits,
    pub language: Language,
}

struct Input {
    path: PathBuf,
    /// Nama asli tanpa ekstensi.
    stem: String,
    pages: u32,
}

/// Di bawah ini hasil OCR biasanya perlu diperiksa satu per satu.
const LOW_CONFIDENCE: f32 = 75.0;

enum OcrPage {
    /// Sudah punya teks sendiri.
    Kept(String),
    Empty,
    Read {
        geometry: Geometry,
        recognized: Recognized,
        confidence: f32,
    },
}

async fn is_pdf(path: &Path) -> Result<bool, AppError> {
    // Jenis file sudah diperiksa saat diunggah; di sini cukup membedakan PDF dari gambar.
    let failed = |error: io::Error| AppError::Internal(format!("read input: {:?}", error.kind()));
    let mut start = [0; 8];
    let mut file = tokio::fs::File::open(path).await.map_err(failed)?;
    file.read_exact(&mut start).await.map_err(failed)?;
    Ok(!start.starts_with(b"\x89PNG") && !start.starts_with(b"\xff\xd8"))
}

/// Satu file hasil yang belum diverifikasi.
struct Part {
    path: PathBuf,
    name: String,
    pages: u32,
}

impl Work<'_> {
    pub async fn process(self, task: &TaskRow) -> Result<Vec<Output>, AppError> {
        let options: ProcessOptions = serde_json::from_value(task.options.clone())
            .map_err(|_| AppError::Internal("stored options are invalid".into()))?;
        let has_password = matches!(
            options,
            ProcessOptions::Lock { .. } | ProcessOptions::Unlock { .. }
        );
        let result = self.dispatch(task, options).await;
        // Selagi task ini masih memegang job, jadi password proses berikutnya tidak mungkin terhapus.
        if has_password {
            self.forget_password(task).await?;
        }
        result
    }

    async fn dispatch(
        &self,
        task: &TaskRow,
        options: ProcessOptions,
    ) -> Result<Vec<Output>, AppError> {
        match options {
            ProcessOptions::ImageToPdf { page_size, .. } => {
                return self.images_to_pdf(task, page_size).await;
            }
            ProcessOptions::DocxToPdf {} => return self.office_to_pdf(task, "docx").await,
            ProcessOptions::XlsxToPdf {} => return self.office_to_pdf(task, "xlsx").await,
            ProcessOptions::PptxToPdf {} => return self.office_to_pdf(task, "pptx").await,
            ProcessOptions::Ocr { languages } => return self.ocr(task, &languages).await,
            ProcessOptions::Repair {} => return self.repair(task).await,
            ProcessOptions::Unlock { .. } => return self.unlock(task).await,
            _ => {}
        }
        let inputs = self.inspect_inputs(task).await?;
        if let ProcessOptions::Merge { .. } = options {
            return self.merge(&inputs).await;
        }
        let [input] = &inputs[..] else {
            return Err(AppError::Internal("tool expects exactly one input".into()));
        };
        match options {
            ProcessOptions::PdfToDocx {} => self.pdf_to_office(input, OfficeKind::Docx).await,
            ProcessOptions::PdfToXlsx { numbers } => {
                self.pdf_to_office(input, OfficeKind::Xlsx(numbers)).await
            }
            ProcessOptions::PdfToPptx {} => self.pdf_to_office(input, OfficeKind::Pptx).await,
            ProcessOptions::PdfToImage {
                format,
                dpi,
                ranges,
            } => self.pdf_to_images(input, format, dpi, &ranges).await,
            ProcessOptions::Merge { .. }
            | ProcessOptions::ImageToPdf { .. }
            | ProcessOptions::DocxToPdf {}
            | ProcessOptions::XlsxToPdf {}
            | ProcessOptions::PptxToPdf {}
            | ProcessOptions::Repair {}
            | ProcessOptions::Unlock { .. }
            | ProcessOptions::Ocr { .. } => unreachable!("ditangani di atas"),
            ProcessOptions::Split { by } => self.split(input, &by).await,
            ProcessOptions::Organize { pages } => self.organize(input, &pages).await,
            ProcessOptions::Edit { .. } => {
                let name = self.named(input, "diedit", "edited");
                self.edit(task, input, name).await
            }
            ProcessOptions::Sign { .. } => {
                let name = self.named(input, "ditandatangani", "signed");
                self.edit(task, input, name).await
            }
            ProcessOptions::Watermark { .. } => {
                let name = self.named(input, "watermark", "watermark");
                self.edit(task, input, name).await
            }
            ProcessOptions::PageNumbers { .. } => {
                let name = self.named(input, "bernomor", "numbered");
                self.edit(task, input, name).await
            }
            ProcessOptions::Compress { preset } => self.compress(input, preset).await,
            ProcessOptions::Lock { .. } => self.lock(task, input).await,
        }
    }

    /// Lokasi dan nama setiap file input, tanpa membuka isinya.
    async fn input_files(&self, task: &TaskRow) -> Result<Vec<(PathBuf, String)>, AppError> {
        let files = {
            let mut connection = self.pool.acquire().await?;
            jobs::inputs(&mut connection, task.job_id).await?
        };
        let mut found = Vec::with_capacity(files.len());
        for file in files {
            let path = self
                .storage
                .locate(task.job_id, &file.relative_path)
                .await?;
            found.push((path, stem(&file.original_name)));
        }
        Ok(found)
    }

    async fn office_to_pdf(
        &self,
        task: &TaskRow,
        extension: &str,
    ) -> Result<Vec<Output>, AppError> {
        let files = self.input_files(task).await?;
        let [(input, stem)] = &files[..] else {
            return Err(AppError::Internal("tool expects exactly one input".into()));
        };
        let converted = self.run.office_to_pdf(input, extension).await?;
        // Hasil LibreOffice dibaca seperti PDF asing: jumlah halaman dan strukturnya diperiksa.
        let pages = self
            .run
            .inspect(&converted)
            .await
            .map_err(|_| AppError::ProcessingFailed("office produced an invalid PDF".into()))?;
        if pages > self.limits.max_pages {
            return Err(AppError::TooManyPages {
                max: self.limits.max_pages,
            });
        }
        // Hasil harus berada langsung di folder kerja untuk bisa didaftarkan.
        let path = self.run.scratch.path("dokumen");
        tokio::fs::rename(&converted, &path)
            .await
            .map_err(|error| AppError::Internal(format!("move result: {:?}", error.kind())))?;
        self.verified(vec![Part {
            path,
            name: format!("{stem}.pdf"),
            pages,
        }])
        .await
    }

    async fn images_to_pdf(&self, task: &TaskRow, size: PageSize) -> Result<Vec<Output>, AppError> {
        let files = self.input_files(task).await?;
        let paths: Vec<_> = files.iter().map(|(path, _)| path.clone()).collect();
        let path = self.run.scratch.path("dokumen");
        self.run.images_to_pdf(&paths, size, &path).await?;
        let name = match &files[..] {
            [(_, stem)] => format!("{stem}.pdf"),
            _ => format!("{}.pdf", self.language.pick("gambar", "images")),
        };
        self.verified(vec![Part {
            path,
            name,
            pages: files.len() as u32,
        }])
        .await
    }

    /// Proses anak membuka ulang file yang ditulisnya sebelum melapor berhasil.
    async fn pdf_to_office(
        &self,
        input: &Input,
        kind: OfficeKind,
    ) -> Result<Vec<Output>, AppError> {
        let format = match kind {
            OfficeKind::Docx => FileFormat::Docx,
            OfficeKind::Xlsx(_) => FileFormat::Xlsx,
            OfficeKind::Pptx => FileFormat::Pptx,
        };
        let path = self.run.scratch.path("office");
        self.run.pdf_to_office(&input.path, kind, &path).await?;
        let extension = match kind {
            OfficeKind::Docx => "docx",
            OfficeKind::Xlsx(_) => "xlsx",
            OfficeKind::Pptx => "pptx",
        };
        Ok(vec![Output {
            path,
            display_name: format!("{}.{extension}", input.stem),
            mime_type: format.mime(),
            page_count: None,
            is_archive: false,
        }])
    }

    async fn pdf_to_images(
        &self,
        input: &Input,
        format: ImageFormat,
        dpi: u16,
        ranges: &[PageRange],
    ) -> Result<Vec<Output>, AppError> {
        if ranges.iter().any(|range| range.to > input.pages) {
            return Err(AppError::PageOutOfRange { pages: input.pages });
        }
        // Halaman yang disebut dua kali cukup diekspor sekali.
        let mut seen = HashSet::new();
        let pages: Vec<u32> = if ranges.is_empty() {
            (1..=input.pages).collect()
        } else {
            ranges
                .iter()
                .flat_map(|range| range.from..=range.to)
                .filter(|page| seen.insert(*page))
                .collect()
        };
        if pages.len() > MAX_OUTPUT_FILES as usize {
            return Err(AppError::TooManyOutputs {
                max: MAX_OUTPUT_FILES,
            });
        }
        let (extension, mime_type) = match format {
            ImageFormat::Jpeg => ("jpg", FileFormat::Jpeg.mime()),
            ImageFormat::Png => ("png", FileFormat::Png.mime()),
        };
        let files = self
            .run
            .render_pages(&input.path, format, dpi, &pages)
            .await?;
        let word = self.page_word();
        let mut outputs: Vec<_> = files
            .into_iter()
            .zip(&pages)
            .map(|(path, page)| Output {
                path,
                display_name: format!("{}-{word}-{page}.{extension}", input.stem),
                mime_type,
                page_count: None,
                is_archive: false,
            })
            .collect();
        if outputs.len() > 1 {
            let name = format!(
                "{}-{}.zip",
                input.stem,
                self.language.pick("gambar", "images")
            );
            let archive = self.archive(&outputs, name).await?;
            outputs.push(archive);
        }
        Ok(outputs)
    }

    /// Memeriksa setiap file satu per satu, sehingga pengguna tahu file mana yang bermasalah.
    async fn inspect_inputs(&self, task: &TaskRow) -> Result<Vec<Input>, AppError> {
        let files = {
            let mut connection = self.pool.acquire().await?;
            jobs::inputs(&mut connection, task.job_id).await?
        };
        let several = files.len() > 1;
        let mut inputs = Vec::with_capacity(files.len());
        let mut total = 0_u32;
        for (index, file) in files.into_iter().enumerate() {
            let path = self
                .storage
                .locate(task.job_id, &file.relative_path)
                .await?;
            let pages = self.run.inspect(&path).await.map_err(|error| {
                let about_file =
                    matches!(error, AppError::CorruptFile | AppError::PasswordProtected);
                if several && about_file {
                    AppError::InFile {
                        position: index + 1,
                        source: Box::new(error),
                    }
                } else {
                    error
                }
            })?;
            jobs::set_page_count(self.pool, file.id, pages).await?;
            total = total.saturating_add(pages);
            if total > self.limits.max_pages {
                return Err(AppError::TooManyPages {
                    max: self.limits.max_pages,
                });
            }
            inputs.push(Input {
                path,
                stem: stem(&file.original_name),
                pages,
            });
        }
        Ok(inputs)
    }

    async fn merge(&self, inputs: &[Input]) -> Result<Vec<Output>, AppError> {
        let sources: Vec<_> = inputs
            .iter()
            .map(|input| (input.path.clone(), "1-z".to_owned()))
            .collect();
        let path = self.run.scratch.path("gabungan");
        self.run.assemble(&sources, &[], None, &path).await?;
        self.verified(vec![Part {
            path,
            name: format!("{}.pdf", self.language.pick("gabungan", "merged")),
            pages: inputs.iter().map(|input| input.pages).sum(),
        }])
        .await
    }

    async fn split(&self, input: &Input, by: &SplitBy) -> Result<Vec<Output>, AppError> {
        by.check_pages(input.pages)?;
        let parts = match by {
            SplitBy::EveryPage => self.split_evenly(input, 1).await?,
            SplitBy::Chunks { size } => self.split_evenly(input, (*size).min(input.pages)).await?,
            SplitBy::Ranges { ranges } => {
                let mut names = Names::new(self.page_word());
                let mut parts = Vec::with_capacity(ranges.len());
                for (index, range) in ranges.iter().enumerate() {
                    let path = self.run.scratch.path(&format!("rentang-{index}"));
                    self.pick(input, &range.label(), &path).await?;
                    parts.push(Part {
                        path,
                        name: names.unique(&input.stem, &range.label()),
                        pages: range.count(),
                    });
                }
                parts
            }
            SplitBy::Extract { ranges } => {
                let path = self.run.scratch.path("pilihan");
                let labels: Vec<_> = ranges.iter().map(|range| range.label()).collect();
                self.pick(input, &labels.join(","), &path).await?;
                vec![Part {
                    path,
                    name: self.named(input, "halaman-terpilih", "selected-pages"),
                    pages: ranges.iter().map(|range| range.count()).sum(),
                }]
            }
        };
        let mut outputs = self.verified(parts).await?;
        if outputs.len() > 1 {
            let archive = self
                .archive(
                    &outputs,
                    format!(
                        "{}-{}.zip",
                        input.stem,
                        self.language.pick("terpisah", "split")
                    ),
                )
                .await?;
            outputs.push(archive);
        }
        Ok(outputs)
    }

    async fn split_evenly(&self, input: &Input, size: u32) -> Result<Vec<Part>, AppError> {
        let files = self.run.split_every(&input.path, size).await?;
        if files.len() != input.pages.div_ceil(size) as usize {
            return Err(AppError::ProcessingFailed(format!(
                "split produced {} files",
                files.len()
            )));
        }
        let word = self.page_word();
        let parts = files.into_iter().zip(0_u32..).map(|(path, index)| {
            let from = index * size + 1;
            let range = PageRange {
                from,
                to: (from + size - 1).min(input.pages),
            };
            Part {
                path,
                name: format!("{}-{word}-{}.pdf", input.stem, range.label()),
                pages: range.count(),
            }
        });
        Ok(parts.collect())
    }

    async fn pick(&self, input: &Input, pages: &str, output: &Path) -> Result<(), AppError> {
        let source = [(input.path.clone(), pages.to_owned())];
        self.run.assemble(&source, &[], None, output).await
    }

    async fn organize(&self, input: &Input, picks: &[PagePick]) -> Result<Vec<Output>, AppError> {
        if picks.iter().any(|pick| pick.page > input.pages) {
            return Err(AppError::PageOutOfRange { pages: input.pages });
        }
        let path = self.arrange(&input.path, input.pages, picks).await?;
        self.verified(vec![Part {
            path,
            name: self.named(input, "diatur", "organized"),
            pages: picks.len() as u32,
        }])
        .await
    }

    /// Menyusun halaman pilihan dengan putarannya ke file baru.
    async fn arrange(
        &self,
        source: &Path,
        total: u32,
        picks: &[PagePick],
    ) -> Result<PathBuf, AppError> {
        let list = |numbers: Vec<String>| numbers.join(",");
        let pages = list(picks.iter().map(|pick| pick.page.to_string()).collect());
        let rotations: Vec<_> = [90, 180, 270]
            .into_iter()
            .filter_map(|degrees| {
                let turned: Vec<_> = picks
                    .iter()
                    .zip(1..)
                    .filter(|(pick, _)| pick.rotate == degrees)
                    .map(|(_, position)| position.to_string())
                    .collect();
                (!turned.is_empty()).then(|| (degrees, list(turned)))
            })
            .collect();
        let kept: HashSet<_> = picks.iter().map(|pick| pick.page).collect();
        let nothing_deleted = kept.len() == total as usize;
        let path = self.run.scratch.path("susunan");
        self.run
            .assemble(
                &[(source.to_owned(), pages)],
                &rotations,
                nothing_deleted.then_some(source),
                &path,
            )
            .await?;
        Ok(path)
    }

    async fn compress(
        &self,
        input: &Input,
        preset: CompressPreset,
    ) -> Result<Vec<Output>, AppError> {
        let scratch = self.run.scratch;
        let normalized = scratch.path("normal");
        self.run.normalize(&input.path, &normalized).await?;
        let shrunk = scratch.path("gambar");
        let source = if self.run.shrink_images(&normalized, &shrunk, preset).await? {
            &shrunk
        } else {
            &normalized
        };
        let path = scratch.path("kompres");
        self.run.pack(source, &path).await?;

        let size = |path: &Path| {
            std::fs::metadata(path)
                .map(|metadata| metadata.len())
                .map_err(|error| AppError::Internal(format!("measure: {:?}", error.kind())))
        };
        // Selisih di bawah 1% tidak ada artinya bagi pengguna.
        if size(&path)? * 100 > size(&input.path)? * 99 {
            return Err(AppError::NotSmaller);
        }
        self.verified(vec![Part {
            path,
            name: self.named(input, "kompres", "compressed"),
            pages: input.pages,
        }])
        .await
    }

    /// Isi editan dan gambarnya diambil dari workspace, bukan dari opsi task.
    async fn edit(
        &self,
        task: &TaskRow,
        input: &Input,
        name: String,
    ) -> Result<Vec<Output>, AppError> {
        let materials = {
            let mut connection = self.pool.acquire().await?;
            jobs::materials(&mut connection, task.job_id).await?
        };
        let (mut edits, mut images) = (None, Vec::new());
        for file in materials {
            let path = self
                .storage
                .locate(task.job_id, &file.relative_path)
                .await?;
            if file.mime_type == jobs::PRIVATE_MIME {
                edits = Some(path);
            } else {
                images.push((file.id, path));
            }
        }
        let edits = edits.ok_or_else(|| AppError::Internal("edits are missing".into()))?;
        let content = tokio::fs::read(&edits)
            .await
            .map_err(|error| AppError::Internal(format!("read edits: {:?}", error.kind())))?;
        let pages: Vec<PageEdit> = serde_json::from_slice(&content)
            .map_err(|_| AppError::Internal("stored edits are invalid".into()))?;
        // Daftarnya terurut, jadi halaman terakhir memiliki nomor terbesar.
        if pages.last().is_none_or(|last| last.page > input.pages) {
            return Err(AppError::PageOutOfRange { pages: input.pages });
        }
        let used = image_ids(&pages);
        images.retain(|(id, _)| used.contains(id));

        let scratch = self.run.scratch;
        let edited = scratch.path("editan");
        let source = if pages.iter().any(PageEdit::draws) {
            let normalized = scratch.path("normal");
            self.run.normalize(&input.path, &normalized).await?;
            self.run
                .edit_pages(&normalized, &edits, &images, &edited)
                .await?;
            &edited
        } else {
            &input.path
        };
        let picks: Vec<_> = pages
            .iter()
            .map(|page| PagePick {
                page: page.page,
                rotate: page.rotate,
            })
            .collect();
        let path = self.arrange(source, input.pages, &picks).await?;
        self.verified(vec![Part {
            path,
            name,
            pages: picks.len() as u32,
        }])
        .await
    }

    /// Satu-satunya file input, tanpa memeriksa isinya.
    async fn only_file(&self, task: &TaskRow) -> Result<(PathBuf, String), AppError> {
        let mut files = self.input_files(task).await?;
        match files.pop() {
            Some(file) if files.is_empty() => Ok(file),
            _ => Err(AppError::Internal("tool expects exactly one input".into())),
        }
    }

    async fn password(&self, task: &TaskRow) -> Result<Password, AppError> {
        let materials = {
            let mut connection = self.pool.acquire().await?;
            jobs::materials(&mut connection, task.job_id).await?
        };
        let file = materials
            .into_iter()
            .find(|file| file.mime_type == jobs::PRIVATE_MIME)
            .ok_or_else(|| AppError::Internal("password is missing".into()))?;
        let path = self
            .storage
            .locate(task.job_id, &file.relative_path)
            .await?;
        let content = tokio::fs::read(&path)
            .await
            .map_err(|error| AppError::Internal(format!("read password: {:?}", error.kind())))?;
        serde_json::from_slice(&content)
            .map_err(|_| AppError::Internal("stored password is invalid".into()))
    }

    /// Password tidak menunggu masa simpan habis, berhasil atau tidak prosesnya.
    async fn forget_password(&self, task: &TaskRow) -> Result<(), AppError> {
        let paths = {
            let mut connection = self.pool.acquire().await?;
            jobs::delete_private(&mut connection, task.job_id).await?
        };
        for path in paths {
            self.storage.remove(task.job_id, &path).await?;
        }
        Ok(())
    }

    async fn lock(&self, task: &TaskRow, input: &Input) -> Result<Vec<Output>, AppError> {
        let password = self.password(task).await?;
        let path = self.run.scratch.path("terkunci");
        self.run.lock(&input.path, &password, &path).await?;
        // Hasil yang masih bisa dibuka tanpa password tidak boleh dirilis.
        if !matches!(
            self.run.inspect(&path).await,
            Err(AppError::PasswordProtected)
        ) {
            return Err(AppError::ProcessingFailed("result is not encrypted".into()));
        }
        self.run.verify(&path, input.pages, Some(&password)).await?;
        Ok(vec![Output {
            path,
            display_name: self.named(input, "terkunci", "locked"),
            mime_type: PDF,
            page_count: Some(input.pages),
            is_archive: false,
        }])
    }

    async fn unlock(&self, task: &TaskRow) -> Result<Vec<Output>, AppError> {
        let (source, stem) = self.only_file(task).await?;
        if !self.run.is_encrypted(&source).await? {
            // File rusak juga terbaca sebagai tidak terkunci.
            self.run.count_pages(&source).await?;
            return Err(AppError::NotEncrypted);
        }
        let password = self.password(task).await?;
        let path = self.run.scratch.path("terbuka");
        self.run.unlock(&source, &password, &path).await?;
        let pages = self.run.inspect(&path).await?;
        self.check_page_limit(pages)?;
        let input = Input {
            path: source,
            stem,
            pages,
        };
        self.verified(vec![Part {
            path,
            name: self.named(&input, "terbuka", "unlocked"),
            pages,
        }])
        .await
    }

    fn check_page_limit(&self, pages: u32) -> Result<(), AppError> {
        let max = self.limits.max_pages;
        if pages > max {
            return Err(AppError::TooManyPages { max });
        }
        Ok(())
    }

    /// Halaman yang ternyata kosong dilaporkan, karena qpdf menganggap isi yang hilang sebagai
    /// berhasil.
    async fn repair(&self, task: &TaskRow) -> Result<Vec<Output>, AppError> {
        let (source, stem) = self.only_file(task).await?;
        if self.run.is_encrypted(&source).await? {
            return Err(AppError::PasswordProtected);
        }
        let (path, pages) = self.run.repair(&source).await?;
        self.check_page_limit(pages)?;
        let empty = self.run.blank_pages(&path).await?;
        if empty.len() >= pages as usize {
            return Err(AppError::BeyondRepair);
        }
        let input = Input {
            path: source,
            stem,
            pages,
        };
        let outputs = self
            .verified(vec![Part {
                path,
                name: self.named(&input, "diperbaiki", "repaired"),
                pages,
            }])
            .await?;
        let report = OcrReport {
            pages,
            empty,
            ..OcrReport::default()
        };
        set_report(self.pool, task, &report).await?;
        Ok(outputs)
    }

    async fn ocr(&self, task: &TaskRow, languages: &[String]) -> Result<Vec<Output>, AppError> {
        if !languages.iter().all(|code| self.run.has_language(code)) {
            return Err(AppError::LanguageUnavailable);
        }
        let files = self.input_files(task).await?;
        let [(path, stem)] = &files[..] else {
            return Err(AppError::Internal("tool expects exactly one input".into()));
        };
        let scratch = self.run.scratch;
        let source = scratch.path("sumber");
        let pages = if is_pdf(path).await? {
            let pages = self.inspect_inputs(task).await?[0].pages;
            if pages > self.limits.ocr_max_pages {
                return Err(AppError::TooManyPages {
                    max: self.limits.ocr_max_pages,
                });
            }
            self.run.normalize(path, &source).await?;
            pages
        } else {
            self.run
                .images_to_pdf(std::slice::from_ref(path), PageSize::Fit, &source)
                .await?;
            1
        };

        let done = AtomicU32::new(0);
        let results: Vec<_> = stream::iter(1..=pages)
            .map(|page| {
                let (source, done) = (&source, &done);
                async move {
                    let result = async {
                        let result = self.ocr_page(source, page, languages).await?;
                        let done = done.fetch_add(1, Ordering::Relaxed) + 1;
                        set_progress(self.pool, task, (done * 95 / pages) as u8).await?;
                        Ok(result)
                    }
                    .await;
                    if result.is_err() {
                        self.run.cancel.cancel();
                    }
                    result
                }
            })
            .buffered(self.limits.ocr_parallel_pages)
            .collect()
            .await;
        let results = all_or_cause(results)?;

        let mut report = OcrReport {
            pages,
            ..OcrReport::default()
        };
        let (mut layers, mut scores, mut text) = (Vec::new(), Vec::new(), String::new());
        let heading = self.language.pick("Halaman", "Page");
        for (page, result) in (1..).zip(results) {
            if pages > 1 {
                text.push_str(&format!("=== {heading} {page} ===\n\n"));
            }
            match result {
                OcrPage::Kept(existing) => {
                    report.kept.push(page);
                    text.push_str(existing.trim());
                }
                OcrPage::Empty => report.empty.push(page),
                OcrPage::Read {
                    geometry,
                    recognized,
                    confidence,
                } => {
                    if confidence < LOW_CONFIDENCE {
                        report.low.push(page);
                    }
                    if geometry.straightened() {
                        report.straightened.push(page);
                    }
                    scores.push(confidence);
                    text.push_str(recognized.text.trim());
                    layers.push((page, geometry, recognized.layer));
                }
            }
            text.push_str("\n\n");
        }
        if layers.is_empty() {
            return Err(if report.kept.is_empty() {
                AppError::NoTextFound
            } else {
                AppError::AlreadyHasText
            });
        }
        report.confidence = Some((scores.iter().sum::<f32>() / scores.len() as f32) as u8);

        let merged = scratch.path("teks");
        self.run.merge_ocr(&source, &layers, &merged).await?;
        let path = scratch.path("dokumen");
        self.run.pack(&merged, &path).await?;
        let mut outputs = self
            .verified(vec![Part {
                path,
                name: format!("{stem}-ocr.pdf"),
                pages,
            }])
            .await?;
        let plain = scratch.path("tulisan");
        tokio::fs::write(&plain, text.replace('\u{c}', ""))
            .await
            .map_err(|error| AppError::Internal(format!("write text: {:?}", error.kind())))?;
        outputs.push(Output {
            path: plain,
            display_name: format!("{stem}-ocr.txt"),
            mime_type: "text/plain; charset=utf-8",
            page_count: None,
            is_archive: false,
        });
        set_report(self.pool, task, &report).await?;
        Ok(outputs)
    }

    async fn ocr_page(
        &self,
        source: &Path,
        page: u32,
        languages: &[String],
    ) -> Result<OcrPage, AppError> {
        let scratch = self.run.scratch;
        let picture = scratch.path(&format!("ocr-{page}-gambar"));
        let existing = scratch.path(&format!("ocr-{page}-teks"));
        let prepared = self
            .run
            .prepare_ocr(source, page, &picture, &existing)
            .await?;
        let geometry = match prepared {
            Prepared::Blank => return Ok(OcrPage::Empty),
            Prepared::HasText => {
                let text = tokio::fs::read(&existing).await.map_err(|error| {
                    AppError::ProcessingFailed(format!("page text: {:?}", error.kind()))
                })?;
                return Ok(OcrPage::Kept(String::from_utf8_lossy(&text).into_owned()));
            }
            Prepared::Scan(geometry) => geometry,
        };
        let name = scratch.path(&format!("ocr-{page}"));
        let recognized = self.run.recognize(&picture, languages, &name).await?;
        // Gambar 300 dpi terlalu besar untuk ditumpuk sampai dokumen selesai.
        let _ = tokio::fs::remove_file(&picture).await;
        Ok(match recognized.confidence {
            Some(confidence) => OcrPage::Read {
                geometry,
                recognized,
                confidence,
            },
            None => OcrPage::Empty,
        })
    }

    fn page_word(&self) -> &'static str {
        self.language.pick("halaman", "page")
    }

    fn named(&self, input: &Input, id: &'static str, en: &'static str) -> String {
        format!("{}-{}.pdf", input.stem, self.language.pick(id, en))
    }

    /// Satu-satunya jalan dari file engine ke hasil yang boleh didaftarkan.
    async fn verified(&self, parts: Vec<Part>) -> Result<Vec<Output>, AppError> {
        stream::iter(parts)
            .map(|part| async move {
                self.run.verify(&part.path, part.pages, None).await?;
                Ok(Output {
                    path: part.path,
                    display_name: part.name,
                    mime_type: PDF,
                    page_count: Some(part.pages),
                    is_archive: false,
                })
            })
            .buffered(PARALLEL_CHECKS)
            .try_collect()
            .await
    }

    async fn archive(&self, outputs: &[Output], name: String) -> Result<Output, AppError> {
        // ZIP tanpa kompresi kira-kira sebesar total isinya.
        if self.run.scratch.size() * 2 > self.run.max_bytes {
            return Err(AppError::OutputTooLarge);
        }
        let path = self.run.scratch.path("semua");
        let entries: Vec<_> = outputs
            .iter()
            .map(|output| (output.path.clone(), output.display_name.clone()))
            .collect();
        let (target, cancel) = (path.clone(), self.run.cancel.clone());
        tokio::task::spawn_blocking(move || -> io::Result<()> {
            let options =
                SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            let mut writer = ZipWriter::new(File::create_new(target)?);
            for (path, name) in entries {
                if cancel.is_cancelled() {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                writer.start_file(name, options)?;
                io::copy(&mut File::open(path)?, &mut writer)?;
            }
            writer.finish()?.sync_all()
        })
        .await
        .map_err(|_| AppError::Internal("archive writer panicked".into()))?
        .map_err(|error| AppError::ProcessingFailed(format!("archive: {:?}", error.kind())))?;
        Ok(Output {
            path,
            display_name: name,
            mime_type: "application/zip",
            page_count: None,
            is_archive: true,
        })
    }
}

/// Satu halaman yang gagal menghentikan halaman lain, tetapi semuanya tetap ditunggu supaya tidak ada
/// proses anak yang masih memegang file kerja. Yang dilaporkan adalah penyebabnya, bukan halaman yang
/// ikut dihentikan.
fn all_or_cause<T>(results: Vec<Result<T, AppError>>) -> Result<Vec<T>, AppError> {
    let (mut values, mut cause) = (Vec::with_capacity(results.len()), None);
    for result in results {
        match result {
            Ok(value) => values.push(value),
            Err(error) if matches!(cause, None | Some(AppError::JobLocked)) => cause = Some(error),
            Err(_) => {}
        }
    }
    cause.map_or(Ok(values), Err)
}

fn stem(name: &str) -> String {
    let base = match name.rsplit_once('.') {
        Some((base, _)) if !base.is_empty() => base,
        _ => name,
    };
    base.chars().take(MAX_STEM_CHARS).collect()
}

/// Rentang yang sama boleh diminta dua kali, tetapi nama di dalam ZIP harus berbeda.
struct Names {
    word: &'static str,
    used: HashSet<String>,
}

impl Names {
    fn new(word: &'static str) -> Self {
        Self {
            word,
            used: HashSet::new(),
        }
    }

    fn unique(&mut self, stem: &str, label: &str) -> String {
        let word = self.word;
        let mut name = format!("{stem}-{word}-{label}.pdf");
        let mut copy = 2;
        while !self.used.insert(name.clone()) {
            name = format!("{stem}-{word}-{label} ({copy}).pdf");
            copy += 1;
        }
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_failing_page_is_reported_instead_of_the_stopped_ones() {
        let failed = || Err::<u8, _>(AppError::ProcessingTimeout);
        let stopped = || Err(AppError::JobLocked);
        let cause = |results| all_or_cause(results).unwrap_err().code();
        assert_eq!(all_or_cause::<u8>(vec![Ok(1), Ok(2)]).unwrap(), [1, 2]);
        let expected = AppError::ProcessingTimeout.code();
        assert_eq!(cause(vec![Ok(1), stopped(), failed(), stopped()]), expected);
        assert_eq!(cause(vec![failed(), stopped()]), expected);
        assert_eq!(cause(vec![stopped()]), AppError::JobLocked.code());
    }
}
