use std::io;

use axum::{
    Json,
    body::{Body, Bytes},
    extract::{
        Multipart, State,
        multipart::{MultipartError, MultipartRejection},
        rejection::JsonRejection,
    },
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Utc};
use futures_util::{Stream, StreamExt, stream};
use pdf_studio_core::{
    config::AppEnv,
    errors::{AppError, ErrorParams},
    language::Language,
    models::{Job, JobFile, OcrReport},
    processing::options::ProcessOptions,
    repositories,
    services::{self, admin::Settings, jobs::Purpose},
    storage::ReceivedFile,
};
use serde::{Deserialize, Serialize};
use sqlx::types::Json as Stored;
use tokio::time::{Instant, timeout_at};
use tokio_util::io::ReaderStream;
use utoipa::ToSchema;
use uuid::Uuid;

use super::access::{COOKIE_NAME, JobAccess};
use crate::{
    AppState,
    errors::{ApiError, ErrorResponse},
    limits::{Action, Client},
};

/// Sedikit di atas masa simpan maksimal; akses tetap ditentukan database.
const COOKIE_MAX_AGE_SECS: u32 = 3600;

#[derive(Deserialize, ToSchema)]
pub struct CreateJob {
    #[schema(example = "merge")]
    tool: String,
}

#[derive(Serialize, ToSchema)]
pub struct JobView {
    id: Uuid,
    tool: String,
    status: String,
    created_at: DateTime<Utc>,
    /// Kosong sampai file pertama diterima.
    expires_at: Option<DateTime<Utc>>,
    server_time: DateTime<Utc>,
    /// Persen; hanya terisi selama status `processing`.
    progress: Option<i16>,
    /// Mutu hasil OCR, setelah selesai.
    report: Option<OcrReport>,
    /// Hanya terisi saat status `failed`.
    error: Option<JobError>,
}

#[derive(Serialize, ToSchema)]
pub struct JobError {
    #[schema(example = "PASSWORD_PROTECTED")]
    code: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<ErrorParams>,
}

impl From<Job> for JobView {
    fn from(job: Job) -> Self {
        let error = match (job.status.as_str(), job.error_code, job.error_message) {
            ("failed", Some(code), Some(message)) => Some(JobError {
                code,
                message,
                params: job.error_params.map(|Stored(params)| params),
            }),
            _ => None,
        };
        let progress = job.progress.filter(|_| job.status == "processing");
        let report = job.report.filter(|_| job.status == "completed");
        Self {
            progress,
            report: report.map(|Stored(report)| report),
            id: job.id,
            tool: job.tool_type,
            status: job.status,
            created_at: job.created_at,
            expires_at: job.expires_at,
            server_time: job.server_time,
            error,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct JobDetail {
    job: JobView,
    files: Vec<JobFile>,
}

#[derive(Serialize, ToSchema)]
pub struct FileList {
    files: Vec<JobFile>,
}

#[derive(Serialize, ToSchema)]
pub struct Uploaded {
    job: JobView,
    file: JobFile,
}

/// Bentuk form untuk dokumentasi; isinya dibaca sebagai stream.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct UploadForm {
    #[schema(value_type = String, format = Binary)]
    file: Vec<u8>,
}

/// Membuat job. Token dikirim lewat cookie HttpOnly yang hanya berlaku untuk job ini;
/// klien non-browser dapat mengirim nilainya sebagai `Authorization: Bearer`.
#[utoipa::path(post, path = "/api/jobs", request_body = CreateJob, responses(
    (status = 201, body = JobView),
    (status = 404, description = "Tool tidak dikenal", body = ErrorResponse)
))]
pub async fn create(
    State(state): State<AppState>,
    client: Client,
    body: Result<Json<CreateJob>, JsonRejection>,
) -> Result<Response, ApiError> {
    state.limiter.take(Action::CreateJob, client)?;
    let Json(body) = body.map_err(|_| AppError::InvalidRequest)?;
    state
        .storage
        .ensure_space(state.config.min_free_disk_bytes)
        .await?;
    let (job, token) = services::jobs::create(&state.pool, &state.storage, &body.tool).await?;
    let cookie = job_cookie(&state, job.id, token.expose(), COOKIE_MAX_AGE_SECS)?;
    Ok((
        StatusCode::CREATED,
        [(header::SET_COOKIE, cookie)],
        Json(JobView::from(job)),
    )
        .into_response())
}

fn job_cookie(
    state: &AppState,
    id: Uuid,
    value: &str,
    max_age: u32,
) -> Result<HeaderValue, AppError> {
    let secure = if state.config.env == AppEnv::Production {
        "; Secure"
    } else {
        ""
    };
    let cookie = format!(
        "{COOKIE_NAME}={value}; Path=/api/jobs/{id}; Max-Age={max_age}; HttpOnly; SameSite=Strict{secure}"
    );
    let mut header = HeaderValue::from_str(&cookie)
        .map_err(|_| AppError::Internal("invalid cookie value".into()))?;
    header.set_sensitive(true);
    Ok(header)
}

#[utoipa::path(get, path = "/api/jobs/{job_id}", params(("job_id" = Uuid, Path)), responses(
    (status = 200, body = JobDetail),
    (status = 404, body = ErrorResponse),
    (status = 410, description = "Kedaluwarsa atau dibatalkan", body = ErrorResponse)
))]
pub async fn show(
    State(state): State<AppState>,
    access: JobAccess,
) -> Result<Json<JobDetail>, ApiError> {
    let files = repositories::jobs::list_files(&state.pool, access.job.id).await?;
    Ok(Json(JobDetail {
        job: access.job.into(),
        files,
    }))
}

/// Menutup akses ke job. File fisik dihapus oleh proses cleanup.
#[utoipa::path(delete, path = "/api/jobs/{job_id}", params(("job_id" = Uuid, Path)), responses(
    (status = 204), (status = 404, body = ErrorResponse), (status = 410, body = ErrorResponse)
))]
pub async fn cancel(
    State(state): State<AppState>,
    access: JobAccess,
) -> Result<Response, ApiError> {
    services::jobs::cancel(&state.pool, access.job.id).await?;
    let cookie = job_cookie(&state, access.job.id, "", 0)?;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

#[utoipa::path(get, path = "/api/jobs/{job_id}/files", params(("job_id" = Uuid, Path)), responses(
    (status = 200, body = FileList),
    (status = 404, body = ErrorResponse),
    (status = 410, body = ErrorResponse)
))]
pub async fn list_files(
    State(state): State<AppState>,
    access: JobAccess,
) -> Result<Json<FileList>, ApiError> {
    let files = repositories::jobs::list_files(&state.pool, access.job.id).await?;
    Ok(Json(FileList { files }))
}

/// Mengunggah satu file dalam field `file`. File pertama memulai masa simpan job.
#[utoipa::path(
    post,
    path = "/api/jobs/{job_id}/files",
    params(("job_id" = Uuid, Path)),
    request_body(content = UploadForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = Uploaded),
        (status = 408, body = ErrorResponse),
        (status = 409, body = ErrorResponse),
        (status = 410, body = ErrorResponse),
        (status = 413, body = ErrorResponse),
        (status = 415, body = ErrorResponse),
        (status = 422, body = ErrorResponse),
        (status = 503, body = ErrorResponse)
    )
)]
pub async fn upload(
    State(state): State<AppState>,
    access: JobAccess,
    client: Client,
    form: Result<Multipart, MultipartRejection>,
) -> Result<(StatusCode, Json<Uploaded>), ApiError> {
    store(state, access, client, Purpose::Input, form).await
}

/// Mengunggah gambar JPG atau PNG untuk disisipkan lewat editor. ID-nya dipakai di opsi `edit`.
#[utoipa::path(
    post,
    path = "/api/jobs/{job_id}/images",
    params(("job_id" = Uuid, Path)),
    request_body(content = UploadForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = Uploaded),
        (status = 404, description = "Bukan job editor", body = ErrorResponse),
        (status = 409, body = ErrorResponse),
        (status = 410, body = ErrorResponse),
        (status = 413, body = ErrorResponse),
        (status = 415, body = ErrorResponse)
    )
)]
pub async fn upload_image(
    State(state): State<AppState>,
    access: JobAccess,
    client: Client,
    form: Result<Multipart, MultipartRejection>,
) -> Result<(StatusCode, Json<Uploaded>), ApiError> {
    store(state, access, client, Purpose::EditorImage, form).await
}

async fn store(
    state: AppState,
    access: JobAccess,
    client: Client,
    purpose: Purpose,
    form: Result<Multipart, MultipartRejection>,
) -> Result<(StatusCode, Json<Uploaded>), ApiError> {
    let form = form.map_err(|_| AppError::InvalidRequest)?;
    if !access.job.accepts_changes() {
        return Err(AppError::JobLocked.into());
    }
    state.limiter.take(Action::Upload, client)?;
    state.limiter.check_upload_quota(client)?;
    let _slot = state
        .upload_slots
        .try_acquire()
        .map_err(|_| AppError::Busy)?;
    let _own_slot = state.limiter.upload_slot(client)?;
    state
        .storage
        .ensure_space(state.config.min_free_disk_bytes)
        .await?;

    let settings = services::admin::settings(&state.pool, &state.config).await?;
    let time_limit = Instant::now() + state.config.upload_timeout;
    let received = timeout_at(
        time_limit.min(access.deadline),
        receive(&state, settings, access.job.id, form),
    )
    .await
    .map_err(|_| {
        if access.deadline <= time_limit {
            AppError::JobExpired
        } else {
            AppError::UploadTimeout
        }
    })??;
    state.limiter.charge_upload(client, received.file.size());
    let (job, file) = services::jobs::add_file(
        &state.pool,
        &state.storage,
        &state.config,
        settings,
        &access.job,
        purpose,
        received.file,
        &received.name,
        received.content_type,
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(Uploaded {
            job: job.into(),
            file,
        }),
    ))
}

struct Received {
    file: ReceivedFile,
    name: String,
    content_type: Option<String>,
}

async fn receive(
    state: &AppState,
    settings: Settings,
    job_id: Uuid,
    mut form: Multipart,
) -> Result<Received, AppError> {
    let max_bytes = settings.max_upload_bytes;
    let rejected = |error: MultipartError| match error.status() {
        StatusCode::PAYLOAD_TOO_LARGE => AppError::FileTooLarge { max_bytes },
        _ => AppError::InvalidRequest,
    };
    let mut field = form
        .next_field()
        .await
        .map_err(rejected)?
        .ok_or(AppError::InvalidRequest)?;
    let name = match (field.name(), field.file_name()) {
        (Some("file"), Some(name)) => name.to_owned(),
        _ => return Err(AppError::InvalidRequest),
    };
    let content_type = field.content_type().map(str::to_owned);

    let mut incoming = state.storage.begin_upload(job_id, max_bytes).await?;
    while let Some(chunk) = field.chunk().await.map_err(rejected)? {
        incoming.write(&chunk).await?;
    }
    drop(field);
    // Satu file per request, supaya progress dan error selalu jelas milik file yang mana.
    if form.next_field().await.map_err(rejected)?.is_some() {
        return Err(AppError::InvalidRequest);
    }
    Ok(Received {
        file: incoming.finish().await?,
        name,
        content_type,
    })
}

#[utoipa::path(
    delete,
    path = "/api/jobs/{job_id}/files/{file_id}",
    params(("job_id" = Uuid, Path), ("file_id" = Uuid, Path)),
    responses(
        (status = 204),
        (status = 404, body = ErrorResponse),
        (status = 409, body = ErrorResponse),
        (status = 410, body = ErrorResponse)
    )
)]
pub async fn remove_file(
    State(state): State<AppState>,
    access: JobAccess,
) -> Result<StatusCode, ApiError> {
    let file_id = access.file_id()?;
    services::jobs::remove_input(&state.pool, &state.storage, access.job.id, file_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Memulai proses. Pantau hasilnya lewat `GET /api/jobs/{job_id}`. Memproses ulang mengganti
/// hasil sebelumnya dan tidak memperpanjang masa simpan.
#[utoipa::path(
    post,
    path = "/api/jobs/{job_id}/process",
    params(
        ("job_id" = Uuid, Path),
        ("Accept-Language" = Option<String>, Header, description = "Bahasa nama file hasil: id atau en")
    ),
    request_body = ProcessOptions,
    responses(
        (status = 202, body = JobView),
        (status = 400, body = ErrorResponse),
        (status = 404, body = ErrorResponse),
        (status = 409, description = "Sedang diproses", body = ErrorResponse),
        (status = 410, body = ErrorResponse),
        (status = 422, description = "Pilihan tidak valid", body = ErrorResponse)
    )
)]
pub async fn process(
    State(state): State<AppState>,
    access: JobAccess,
    client: Client,
    headers: HeaderMap,
    body: Result<Json<ProcessOptions>, JsonRejection>,
) -> Result<(StatusCode, Json<JobView>), ApiError> {
    state.limiter.take(Action::Process, client)?;
    let Json(options) = body.map_err(|_| AppError::InvalidRequest)?;
    let accepted = headers.get(header::ACCEPT_LANGUAGE);
    let language = Language::from_header(accepted.and_then(|value| value.to_str().ok()));
    let reservation = state
        .limiter
        .reserve_job(&state.pool, client, access.job.id)
        .await?;
    let job = services::jobs::start(
        &state.pool,
        &state.storage,
        &state.config,
        access.job.id,
        &options,
        language,
    )
    .await?;
    reservation.started();
    Ok((StatusCode::ACCEPTED, Json(job.into())))
}

/// Mengunduh file milik job. Stream yang masih berjalan diputus saat masa simpan habis.
#[utoipa::path(
    get,
    path = "/api/jobs/{job_id}/download/{file_id}",
    params(("job_id" = Uuid, Path), ("file_id" = Uuid, Path)),
    responses(
        (status = 200, content_type = "application/octet-stream"),
        (status = 404, body = ErrorResponse),
        (status = 410, body = ErrorResponse)
    )
)]
pub async fn download(
    State(state): State<AppState>,
    access: JobAccess,
) -> Result<Response, ApiError> {
    let file = repositories::jobs::find_file(&state.pool, access.job.id, access.file_id()?)
        .await?
        .ok_or(AppError::NotFound)?;
    let content = state
        .storage
        .open(access.job.id, &file.relative_path)
        .await?;
    let headers: [(HeaderName, HeaderValue); 4] = [
        (header::CONTENT_TYPE, header_value(&file.mime_type)?),
        (header::CONTENT_LENGTH, HeaderValue::from(file.size_bytes)),
        (
            header::CONTENT_DISPOSITION,
            header_value(&attachment(&file.original_name))?,
        ),
        (
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("default-src 'none'; sandbox"),
        ),
    ];
    let body = until(access.deadline, ReaderStream::new(content));
    Ok((headers, Body::from_stream(body)).into_response())
}

fn header_value(value: &str) -> Result<HeaderValue, AppError> {
    HeaderValue::from_str(value).map_err(|_| AppError::Internal("invalid header value".into()))
}

/// Nama asli dikodekan menurut RFC 5987, sehingga tidak dapat menyisipkan header. Nama ASCII di
/// depannya untuk browser yang tidak membaca bentuk itu; tanpa itu file diberi nama ID-nya.
fn attachment(name: &str) -> String {
    let mut encoded = String::new();
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    let plain: String = name
        .chars()
        .map(|c| match c {
            '"' | '\\' | '%' => '_',
            ' '..='~' => c,
            _ => '_',
        })
        .collect();
    format!("attachment; filename=\"{plain}\"; filename*=UTF-8''{encoded}")
}

/// Berakhir dengan error, bukan selesai normal, supaya klien tahu unduhannya tidak lengkap.
fn until<S>(deadline: Instant, source: S) -> impl Stream<Item = io::Result<Bytes>>
where
    S: Stream<Item = io::Result<Bytes>> + Unpin,
{
    stream::unfold(Some(source), move |source| async move {
        let mut source = source?;
        if Instant::now() >= deadline {
            return Some((Err(io::ErrorKind::TimedOut.into()), None));
        }
        match timeout_at(deadline, source.next()).await {
            Ok(item) => item.map(|chunk| (chunk, Some(source))),
            Err(_) => Some((Err(io::ErrorKind::TimedOut.into()), None)),
        }
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn attachment_name_cannot_inject_headers() {
        assert_eq!(
            attachment("lap\"or\\an;\r\n é.pdf"),
            "attachment; filename=\"lap_or_an;__ _.pdf\"; \
             filename*=UTF-8''lap%22or%5Can%3B%0D%0A%20%C3%A9.pdf"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn running_download_is_cut_at_the_deadline() {
        let endless = Box::pin(stream::unfold((), |()| async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            Some((Ok(Bytes::from_static(b"x")), ()))
        }));
        let deadline = Instant::now() + Duration::from_millis(3500);
        let items: Vec<_> = until(deadline, endless).collect().await;
        assert_eq!(items.len(), 4);
        assert!(items[..3].iter().all(Result::is_ok));
        assert_eq!(
            items[3].as_ref().unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
    }
}
