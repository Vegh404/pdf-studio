//! Mengambil task dari antrean dan mengolah dokumen lewat proses anak.

pub mod child;
pub mod engine;
mod tools;

use std::time::Duration;

use pdf_studio_core::{
    config::Config,
    errors::AppError,
    repositories::{cleanup::heartbeat, report_ocr_languages},
    storage::JobStorage,
    workers::{
        PROCESSING_WORKER,
        tasks::{Outcome, TaskWorker, Timing},
    },
};
use sqlx::PgPool;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::{engine::Engine, tools::Work};

const IDLE_WAIT: Duration = Duration::from_millis(500);
const ERROR_WAIT: Duration = Duration::from_secs(5);
const HEARTBEAT_EVERY: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub timeout: Duration,
    pub max_pages: u32,
    /// Batas ruang disk satu proses, termasuk file perantara dan ZIP.
    pub max_scratch_bytes: u64,
    /// Batas memori satu proses anak.
    pub max_memory_bytes: u64,
    pub ocr_timeout: Duration,
    pub ocr_max_pages: u32,
    pub ocr_parallel_pages: usize,
}

pub struct Processor {
    pool: PgPool,
    storage: JobStorage,
    engine: Engine,
    tasks: TaskWorker,
    limits: Limits,
}

impl Processor {
    pub fn new(pool: PgPool, storage: JobStorage, engine: Engine, config: &Config) -> Self {
        Self {
            tasks: TaskWorker::new(pool.clone(), storage.clone(), Timing::default()),
            pool,
            storage,
            engine,
            limits: Limits {
                timeout: config.process_timeout,
                max_pages: config.max_pages_per_job,
                max_scratch_bytes: config.max_job_bytes * 3,
                max_memory_bytes: config.engine_memory_bytes,
                ocr_timeout: config.ocr_timeout,
                ocr_max_pages: config.ocr_max_pages,
                ocr_parallel_pages: config.ocr_parallel_pages,
            },
        }
    }

    /// Memproses antrean sampai `stop`. Dokumen yang sedang diproses dituntaskan lebih dulu.
    pub async fn run(&self, stop: CancellationToken) {
        tokio::select! {
            () = self.work_until(&stop) => {}
            // Terpisah dari pekerjaan, supaya dokumen besar tidak terlihat seperti worker mati.
            () = self.report_alive() => {}
        }
    }

    async fn work_until(&self, stop: &CancellationToken) {
        while !stop.is_cancelled() {
            let pause = match self.run_next().await {
                Ok(Some(_)) => continue,
                Ok(None) => IDLE_WAIT,
                Err(error) => {
                    tracing::error!(alert = "processing_queue_failed", detail = %error);
                    ERROR_WAIT
                }
            };
            tokio::select! {
                () = stop.cancelled() => {}
                () = tokio::time::sleep(pause) => {}
            }
        }
    }

    async fn report_alive(&self) {
        let mut ticks = tokio::time::interval(HEARTBEAT_EVERY);
        loop {
            ticks.tick().await;
            let healthy = self.storage.verify().await.is_ok();
            let languages = self.engine.ocr_languages();
            let report = async {
                heartbeat(&self.pool, self.tasks.id(), PROCESSING_WORKER, healthy).await?;
                report_ocr_languages(&self.pool, self.tasks.id(), &languages).await
            };
            if let Err(error) = report.await {
                tracing::error!(alert = "processing_heartbeat_failed", detail = %error);
            }
        }
    }

    /// Mengerjakan satu task. `None` jika antrean kosong.
    pub async fn run_next(&self) -> Result<Option<Outcome>, AppError> {
        let Some(task) = self.tasks.claim().await? else {
            return Ok(None);
        };
        let started = Instant::now();
        // Dibuang setelah hasil didaftarkan, sehingga file perantara tidak pernah tertinggal.
        let scratch = self.storage.scratch(task.job_id);
        let mut limits = self.limits;
        if task.tool_type == "ocr" {
            limits.timeout = limits.ocr_timeout;
        }
        let outcome = self
            .tasks
            .run(&task, |cancel| {
                let work = Work {
                    pool: &self.pool,
                    storage: &self.storage,
                    run: self.engine.start(&scratch, limits, cancel),
                    limits,
                    language: task.language,
                };
                work.process(&task)
            })
            .await?;
        tracing::info!(
            task_id = %task.id,
            tool = task.tool_type,
            outcome = ?outcome,
            elapsed_ms = started.elapsed().as_millis() as u64,
            "task finished"
        );
        Ok(Some(outcome))
    }
}
