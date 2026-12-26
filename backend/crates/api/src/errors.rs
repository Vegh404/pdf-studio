//! Bentuk error HTTP yang sama untuk seluruh API.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use pdf_studio_core::errors::{AppError, ErrorParams};
use serde::Serialize;
use utoipa::ToSchema;

use crate::middleware::current_request_id;

#[derive(Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    #[schema(example = "NOT_FOUND")]
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<ErrorParams>,
    pub request_id: String,
}

pub struct ApiError(pub AppError);

impl From<AppError> for ApiError {
    fn from(error: AppError) -> Self {
        Self(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let error = match &self.0 {
            AppError::InFile { source, .. } => source.as_ref(),
            other => other,
        };
        let status = match error {
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::InvalidLogin | AppError::NotSignedIn => StatusCode::UNAUTHORIZED,
            AppError::Forbidden => StatusCode::FORBIDDEN,
            AppError::TooManyAttempts
            | AppError::RateLimited { .. }
            | AppError::TooManyActive { .. } => StatusCode::TOO_MANY_REQUESTS,
            AppError::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            AppError::InvalidRequest => StatusCode::BAD_REQUEST,
            AppError::JobExpired | AppError::JobCancelled => StatusCode::GONE,
            AppError::JobLocked | AppError::TooManyFiles { .. } => StatusCode::CONFLICT,
            AppError::FileTooLarge { .. } | AppError::JobTooLarge { .. } => {
                StatusCode::PAYLOAD_TOO_LARGE
            }
            AppError::UnsupportedFile | AppError::FileMismatch => {
                StatusCode::UNSUPPORTED_MEDIA_TYPE
            }
            AppError::InvalidOptions(_)
            | AppError::NotEnoughFiles { .. }
            | AppError::PasswordProtected
            | AppError::NotEncrypted
            | AppError::WrongDocumentPassword
            | AppError::InvalidDocumentPassword
            | AppError::BeyondRepair
            | AppError::TooManyPages { .. }
            | AppError::PageOutOfRange { .. }
            | AppError::TooManyOutputs { .. }
            | AppError::OutputTooLarge
            | AppError::NotSmaller
            | AppError::NeedsOcr
            | AppError::NoTables
            | AppError::AlreadyHasText
            | AppError::NoTextFound
            | AppError::LanguageUnavailable
            | AppError::UnsupportedText
            | AppError::ImageTooLarge
            | AppError::TooComplex
            | AppError::EmptyFile
            | AppError::WrongPassword
            | AppError::WeakPassword
            | AppError::CorruptFile => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::UploadTimeout => StatusCode::REQUEST_TIMEOUT,
            AppError::Busy | AppError::StorageFull | AppError::Unavailable(_) => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            AppError::ProcessingTimeout
            | AppError::ProcessingFailed(_)
            | AppError::InFile { .. }
            | AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        if status.is_server_error() {
            tracing::error!(code = self.0.code(), detail = %self.0, "request failed");
        }
        let body = ErrorResponse {
            error: ErrorBody {
                code: self.0.code(),
                message: self.0.public_message(),
                params: self.0.params(),
                request_id: current_request_id(),
            },
        };
        let mut response = (status, Json(body)).into_response();
        if let AppError::RateLimited { retry_after } = self.0 {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(retry_after));
        }
        response
    }
}

pub async fn not_found() -> ApiError {
    AppError::NotFound.into()
}

pub async fn method_not_allowed() -> ApiError {
    AppError::MethodNotAllowed.into()
}
