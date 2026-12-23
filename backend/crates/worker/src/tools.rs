//! Alur tiap tool: periksa input, susun, verifikasi hasil, lalu serahkan untuk didaftarkan.

use std::{
    collections::HashSet,
    fs::File,
    io,
    path::{Path, PathBuf},
};

use futures_util::{StreamExt, TryStreamExt, stream};
use pdf_studio_core::{
    errors::AppError,
    processing::options::{CompressPreset, PagePick, PageRange, ProcessOptions, SplitBy},
    repositories::{jobs, tasks::TaskRow},
    storage::JobStorage,
    workers::tasks::Output,
};
use sqlx::PgPool;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::engine::Run;

const PDF: &str = "application/pdf";
const PARALLEL_CHECKS: usize = 4;
/// Menyisakan ruang untuk keterangan halaman di batas 255 karakter nama file.
const MAX_STEM_CHARS: usize = 150;

pub struct Work<'a> {
    pub pool: &'a PgPool,
    pub storage: &'a JobStorage,
    pub run: Run<'a>,
    pub max_pages: u32,
}

struct Input {
    path: PathBuf,
    /// Nama asli tanpa ekstensi.
    stem: String,
    pages: u32,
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
        let inputs = self.inspect_inputs(task).await?;
        if let ProcessOptions::Merge { .. } = options {
            return self.merge(&inputs).await;
        }
        let [input] = &inputs[..] else {
            return Err(AppError::Internal("tool expects exactly one input".into()));
        };
        match options {
            ProcessOptions::Merge { .. } => unreachable!("ditangani di atas"),
            ProcessOptions::Split { by } => self.split(input, &by).await,
            ProcessOptions::Organize { pages } => self.organize(input, &pages).await,
            ProcessOptions::Compress { preset } => self.compress(input, preset).await,
        }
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
            if total > self.max_pages {
                return Err(AppError::TooManyPages {
                    max: self.max_pages,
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
            name: "gabungan.pdf".into(),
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
                let mut names = Names::default();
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
                    name: format!("{}-halaman-terpilih.pdf", input.stem),
                    pages: ranges.iter().map(|range| range.count()).sum(),
                }]
            }
        };
        let mut outputs = self.verified(parts).await?;
        if outputs.len() > 1 {
            let archive = self.archive(&outputs, &input.stem).await?;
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
        let parts = files.into_iter().zip(0_u32..).map(|(path, index)| {
            let from = index * size + 1;
            let range = PageRange {
                from,
                to: (from + size - 1).min(input.pages),
            };
            Part {
                path,
                name: format!("{}-halaman-{}.pdf", input.stem, range.label()),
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
        let nothing_deleted = kept.len() == input.pages as usize;
        let path = self.run.scratch.path("susunan");
        self.run
            .assemble(
                &[(input.path.clone(), pages)],
                &rotations,
                nothing_deleted.then_some(input.path.as_path()),
                &path,
            )
            .await?;
        self.verified(vec![Part {
            path,
            name: format!("{}-diatur.pdf", input.stem),
            pages: picks.len() as u32,
        }])
        .await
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
            name: format!("{}-kompres.pdf", input.stem),
            pages: input.pages,
        }])
        .await
    }

    /// Satu-satunya jalan dari file engine ke hasil yang boleh didaftarkan.
    async fn verified(&self, parts: Vec<Part>) -> Result<Vec<Output>, AppError> {
        stream::iter(parts)
            .map(|part| async move {
                self.run.verify(&part.path, part.pages).await?;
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

    async fn archive(&self, outputs: &[Output], stem: &str) -> Result<Output, AppError> {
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
            display_name: format!("{stem}-terpisah.zip"),
            mime_type: "application/zip",
            page_count: None,
            is_archive: true,
        })
    }
}

fn stem(name: &str) -> String {
    let base = match name.rsplit_once('.') {
        Some((base, _)) if !base.is_empty() => base,
        _ => name,
    };
    base.chars().take(MAX_STEM_CHARS).collect()
}

/// Rentang yang sama boleh diminta dua kali, tetapi nama di dalam ZIP harus berbeda.
#[derive(Default)]
struct Names(HashSet<String>);

impl Names {
    fn unique(&mut self, stem: &str, label: &str) -> String {
        let mut name = format!("{stem}-halaman-{label}.pdf");
        let mut copy = 2;
        while !self.0.insert(name.clone()) {
            name = format!("{stem}-halaman-{label} ({copy}).pdf");
            copy += 1;
        }
        name
    }
}
