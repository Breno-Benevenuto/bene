use crate::error::{map_party, map_resolve};
use crate::PlaybackHub;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use bene_core::playback::Track;
use bene_party::{Service, View};
use bene_provider;
use futures::StreamExt;
use serde::Deserialize;
use std::convert::Infallible;
use std::sync::Arc;
use tokio_stream::wrappers::BroadcastStream;

#[derive(Clone)]
pub struct AppState {
    pub parties: Arc<Service>,
    pub playback: Arc<PlaybackHub>,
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
        .route("/v1/parties/:code/stream", get(party_stream))
        .route("/v1/resolve", post(resolve_track))
        .with_state(state)
}

#[derive(Deserialize)]
struct StreamQuery {
    session: String,
}

#[derive(Deserialize)]
struct TrackBody {
    track: Option<Track>,
    query: Option<String>,
}

#[derive(Deserialize)]
struct ResolveBody {
    query: String,
}

async fn resolve_query(q: String) -> Result<Track, Response> {
    let q = q.trim().to_string();
    if q.is_empty() {
        return Err(map_party(bene_party::PartyError::Invalid));
    }
    tokio::task::spawn_blocking(move || bene_provider::resolve_query(&q).map_err(map_resolve))
        .await
        .map_err(|_| map_party(bene_party::PartyError::Invalid))?
}

async fn body_to_track(body: TrackBody) -> Result<Track, Response> {
    if let Some(q) = body.query.filter(|s| !s.trim().is_empty()) {
        return resolve_query(q).await;
    }
    body.track
        .filter(|t| !t.video_id.is_empty())
        .ok_or_else(|| map_party(bene_party::PartyError::Invalid))
}

async fn resolve_track(
    headers: HeaderMap,
    State(st): State<AppState>,
    Json(body): Json<ResolveBody>,
) -> Result<Json<Track>, Response> {
    let session = session(&headers);
    if session.is_empty() {
        return Err(map_party(bene_party::PartyError::Forbidden));
    }
    let _ = st.parties.gate_write(&session).await.map_err(map_party)?;
    let track = resolve_query(body.query).await?;
    Ok(Json(track))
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
    let track = body_to_track(body).await?;
    let view = st
        .parties
        .start_track(&code, &session, track)
        .await
        .map_err(map_party)?;
    st.playback.sync(&code, &view.playback).await;
    Ok(Json(view))
}

async fn enqueue(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<TrackBody>,
) -> Result<Json<View>, Response> {
    let session = session(&headers);
    let track = body_to_track(body).await?;
    let view = st
        .parties
        .enqueue_track(&code, &session, track)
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
    st.playback.sync(&code, &view.playback).await;
    Ok(Json(view))
}

async fn party_stream(
    State(st): State<AppState>,
    Path(code): Path<String>,
    Query(q): Query<StreamQuery>,
) -> Result<Response, Response> {
  if q.session.trim().is_empty() {
    return Err(map_party(bene_party::PartyError::Forbidden));
  }
  let view = st
    .parties
    .get(&code, q.session.trim())
    .await
    .map_err(map_party)?;
  st.playback.sync(&code, &view.playback).await;
  let Some(rx) = st.playback.subscribe(&code).await else {
    return Err((
      StatusCode::SERVICE_UNAVAILABLE,
      Json(serde_json::json!({"error": "nada tocando ou party pausada"})),
    )
      .into_response());
  };
  let stream = BroadcastStream::new(rx).filter_map(|item| async move {
    match item {
      Ok(bytes) => Some(Ok::<_, Infallible>(bytes)),
      Err(_) => None,
    }
  });
  let body = Body::from_stream(stream);
  let mut resp = Response::new(body);
  *resp.status_mut() = StatusCode::OK;
  resp.headers_mut().insert(
    axum::http::header::CONTENT_TYPE,
    HeaderValue::from_static("application/octet-stream"),
  );
  Ok(resp)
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
        let st = AppState {
            parties: parties.clone(),
            playback: PlaybackHub::new(parties.clone()),
        };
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