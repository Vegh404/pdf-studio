use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, header},
};
use pdf_studio_core::{errors::AppError, language::Language, services::admin};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    AppState,
    assistant::{Message, instructions, language_of},
    errors::{ApiError, ErrorResponse},
    limits::{Action, Client},
};

const MAX_QUESTION: usize = 200;
const MAX_REMEMBERED_ANSWER: usize = 600;
const MAX_HISTORY: usize = 2;

#[derive(Deserialize, ToSchema)]
pub struct ChatQuestion {
    /// Paling panjang 200 karakter.
    question: String,
    /// Obrolan sebelumnya, paling banyak 2. Server tidak menyimpannya.
    #[serde(default)]
    history: Vec<ChatExchange>,
}

#[derive(Deserialize, ToSchema)]
pub struct ChatExchange {
    question: String,
    answer: String,
}

#[derive(Serialize, ToSchema)]
pub struct ChatAnswer {
    answer: String,
}

fn checked(text: String, max: usize) -> Result<String, AppError> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > max {
        return Err(AppError::InvalidRequest);
    }
    Ok(text.to_owned())
}

/// Bertanya kepada Lavi. Pertanyaan diteruskan ke Cloudflare Workers AI dan tidak dicatat di sini.
#[utoipa::path(post, path = "/api/chat", request_body = ChatQuestion, responses(
    (status = 200, body = ChatAnswer),
    (status = 404, description = "Asisten tidak dinyalakan", body = ErrorResponse),
    (status = 429, description = "Jatah pertanyaan habis", body = ErrorResponse),
    (status = 503, description = "Asisten sedang tidak bisa menjawab", body = ErrorResponse)
))]
pub async fn ask(
    State(state): State<AppState>,
    client: Client,
    headers: HeaderMap,
    body: Result<Json<ChatQuestion>, JsonRejection>,
) -> Result<Json<ChatAnswer>, ApiError> {
    let assistant = state.assistant.clone().ok_or(AppError::NotFound)?;
    let Json(body) = body.map_err(|_| AppError::InvalidRequest)?;
    let question = checked(body.question, MAX_QUESTION)?;
    if body.history.len() > MAX_HISTORY {
        return Err(AppError::InvalidRequest.into());
    }
    let mut history = Vec::with_capacity(MAX_HISTORY * 2);
    for exchange in body.history {
        history.push(Message {
            role: "user",
            content: checked(exchange.question, MAX_QUESTION)?,
        });
        history.push(Message {
            role: "assistant",
            content: checked(exchange.answer, MAX_REMEMBERED_ANSWER)?,
        });
    }
    state.limiter.take(Action::Chat, client)?;

    let page = headers.get(header::ACCEPT_LANGUAGE);
    let page = Language::from_header(page.and_then(|value| value.to_str().ok()));
    let reply = language_of(&question, page);
    let settings = admin::settings(&state.pool, &state.config).await?;
    let mut messages = vec![Message {
        role: "system",
        content: instructions(&settings, state.config.max_files_per_job, page, reply),
    }];
    messages.append(&mut history);
    messages.push(Message {
        role: "user",
        content: question,
    });
    let answer = assistant.ask(messages).await?;
    Ok(Json(ChatAnswer { answer }))
}
