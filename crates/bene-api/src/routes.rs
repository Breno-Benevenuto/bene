use crate::error::map_party;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use bene_core::playback::Track;
use bene_party::{Service, View};
use bene_provider;
use serde::Deserialize;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub parties: Arc<Service>,
}

#[derive(Deserialize)]
struct NickBody {
    nickname: String,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/providers", get(providers))
        .route("/v1/parties", post(create))
        .route("/v1/parties/:code/join", post(join))
        .route("/v1/parties/:code/leave", post(leave))
        .route("/v1/parties/:code", get(get_party))
        .route("/v1/parties/:code/play", post(play_track))
        .route("/v1/parties/:code/queue", post(enqueue))
        .route("/v1/parties/:code/control/:action", post(control))
        .with_state(state)
}

#[derive(Deserialize)]
struct TrackBody {
    track: Track,
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn providers() -> impl IntoResponse {
    Json(serde_json::json!({ "providers": bene_provider::list() }))
}

fn session(headers: &HeaderMap) -> String {
    headers
        .get("x-bene-session")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .trim()
        .to_string()
}

async fn create(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<NickBody>,
) -> Result<(StatusCode, Json<View>), Response> {
    let session = session(&headers);
    let view = st
        .parties
        .create(&session, &body.nickname)
        .await
        .map_err(map_party)?;
    Ok((StatusCode::CREATED, Json(view)))
}

async fn join(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<NickBody>,
) -> Result<Json<View>, Response> {
    let session = session(&headers);
    let view = st
        .parties
        .join(&code, &session, &body.nickname)
        .await
        .map_err(map_party)?;
    Ok(Json(view))
}

async fn leave(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
) -> Result<Json<serde_json::Value>, Response> {
    let session = session(&headers);
    let out = st.parties.leave(&code, &session).await.map_err(map_party)?;
    Ok(Json(serde_json::json!({
        "closed": out.closed,
        "newHost": out.new_host,
    })))
}

async fn get_party(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
) -> Result<Json<View>, Response> {
    let session = session(&headers);
    let view = st.parties.get(&code, &session).await.map_err(map_party)?;
    Ok(Json(view))
}

async fn play_track(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<TrackBody>,
) -> Result<Json<View>, Response> {
    let session = session(&headers);
    let view = st
        .parties
        .start_track(&code, &session, body.track)
        .await
        .map_err(map_party)?;
    Ok(Json(view))
}

async fn enqueue(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<TrackBody>,
) -> Result<Json<View>, Response> {
    let session = session(&headers);
    let view = st
        .parties
        .enqueue_track(&code, &session, body.track)
        .await
        .map_err(map_party)?;
    Ok(Json(view))
}

async fn control(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path((code, action)): Path<(String, String)>,
) -> Result<Json<View>, Response> {
    let session = session(&headers);
    let view = st
        .parties
        .control(&code, &session, &action)
        .await
        .map_err(map_party)?;
    Ok(Json(view))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bene_core::limit::Set;
    use bene_party::PartyError;
    use bene_store::MemoryStore;

    #[tokio::test]
    async fn member_cannot_control() {
        let store = Arc::new(MemoryStore::new()) as Arc<dyn bene_store::Store>;
        let parties = Arc::new(Service {
            store: store.clone(),
            limits: Set::default_limits(),
        });
        let st = AppState { parties: parties.clone() };
        let host = "aaaaaaaaaaaaaaaa";
        let guest = "bbbbbbbbbbbbbbbb";
        let view = st.parties.create(host, "Host").await.unwrap();
        st.parties.join(&view.code, guest, "Guest").await.unwrap();
        assert!(matches!(
            st.parties.control(&view.code, guest, "play").await,
            Err(PartyError::Forbidden)
        ));
    }
}