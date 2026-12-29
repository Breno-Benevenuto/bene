use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use bene_party::PartyError;
use bene_provider::ResolveError;
use serde::Serialize;

#[derive(Serialize)]
struct ErrBody {
    code: &'static str,
    message: &'static str,
    error: String,
}

pub fn map_party(err: PartyError) -> Response {
    let (status, code, message) = match err {
        PartyError::Invalid => (StatusCode::BAD_REQUEST, "invalid", "invalid request"),
        PartyError::NotFound => (StatusCode::NOT_FOUND, "not_found", "party not found"),
        PartyError::Forbidden => (StatusCode::FORBIDDEN, "forbidden", "not allowed"),
        PartyError::Full => (StatusCode::CONFLICT, "full", "party is full"),
        PartyError::NickTaken => (StatusCode::CONFLICT, "nickname_taken", "nickname in use"),
        PartyError::Limited => (StatusCode::TOO_MANY_REQUESTS, "limited", "rate or quota exceeded"),
    };
    (
        status,
        Json(ErrBody {
            code,
            message,
            error: err.to_string(),
        }),
    )
        .into_response()
}

pub fn map_resolve(err: ResolveError) -> Response {
    let (status, code, message) = match err {
        ResolveError::NoYtDlp => (
            StatusCode::SERVICE_UNAVAILABLE,
            "no_ytdlp",
            "yt-dlp not installed on server",
        ),
        ResolveError::NoMatch => (StatusCode::NOT_FOUND, "no_match", "no match"),
        ResolveError::Tool(_) => (StatusCode::BAD_GATEWAY, "resolve_failed", "resolve failed"),
    };
    (
        status,
        Json(ErrBody {
            code,
            message,
            error: err.to_string(),
        }),
    )
        .into_response()
}