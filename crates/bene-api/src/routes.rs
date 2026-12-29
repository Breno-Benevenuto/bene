use crate::error::map_party;
use axum::extract::{Path, Query, State, WebSocketUpgrade};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use bene_party::{PartyError, Service, View};
use bene_provider;
use bene_realtime::{Broadcaster, Event, LocalHub};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub parties: Arc<Service>,
    pub bus: Arc<dyn Broadcaster>,
    pub hub: Arc<LocalHub>,
}

#[derive(Deserialize)]
struct NickBody {
    nickname: String,
}

#[derive(Deserialize)]
struct WsQuery {
    code: String,
    session: Option<String>,
    conn: Option<String>,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/providers", get(providers))
        .route("/v1/parties", post(create))
        .route("/v1/parties/:code/join", post(join))
        .route("/v1/parties/:code/leave", post(leave))
        .route("/v1/parties/:code", get(get_party))
        .route("/v1/parties/:code/control/:action", post(control))
        .route("/v1/ws", get(ws))
        .with_state(state)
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
    let view = st.parties.create(&session, &body.nickname).await.map_err(map_party)?;
    push(&st, &view.code, "party.updated", &view).await;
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
    push(&st, &view.code, "party.updated", &view).await;
    Ok(Json(view))
}

async fn leave(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
) -> Result<Json<serde_json::Value>, Response> {
    let session = session(&headers);
    let out = st.parties.leave(&code, &session).await.map_err(map_party)?;
    if out.closed {
        let _ = st
            .bus
            .broadcast(
                &code,
                Event {
                    kind: "party.closed".into(),
                    data: serde_json::json!({ "code": code }),
                },
            )
            .await;
    } else if let Ok(view) = st.parties.public_view(&code).await {
        push(&st, &code, "party.updated", &view).await;
    }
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

async fn control(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path((code, action)): Path<(String, String)>,
) -> Result<(StatusCode, Json<serde_json::Value>), Response> {
    let session = session(&headers);
    st.parties
        .control(&code, &session, &action)
        .await
        .map_err(map_party)?;
    Ok((StatusCode::ACCEPTED, Json(serde_json::json!({ "status": "queued" }))))
}

async fn ws(
    ws: WebSocketUpgrade,
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<WsQuery>,
) -> Result<impl IntoResponse, Response> {
    let session = q
        .session
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| session(&headers));
    let code = bene_core::code::normalize(&q.code);
    let conn_id = q
        .conn
        .filter(|c| !c.is_empty())
        .unwrap_or_else(bene_core::id::new_session_id);
    let view = st
        .parties
        .connect(&code, &session, &conn_id)
        .await
        .map_err(map_party)?;
    let hub = st.hub.clone();
    let parties = st.parties.clone();
    let bus = st.bus.clone();
    let party_code = code.clone();
    Ok(ws.on_upgrade(move |socket| async move {
        let snap = Event {
            kind: "party.snapshot".into(),
            data: serde_json::to_value(&view).unwrap_or_default(),
        };
        let body = serde_json::to_string(&snap).unwrap();
        hub.attach(
            party_code.clone(),
            conn_id.clone(),
            socket,
            Some(body),
        )
        .await;
        let _ = parties.disconnect(&conn_id).await;
        let _ = bus
            .broadcast(
                &party_code,
                Event {
                    kind: "member.disconnected".into(),
                    data: serde_json::json!({ "connId": conn_id }),
                },
            )
            .await;
    }))
}

async fn push(st: &AppState, code: &str, kind: &str, view: &View) {
    let _ = st
        .bus
        .broadcast(
            code,
            Event {
                kind: kind.to_string(),
                data: serde_json::to_value(view).unwrap_or_default(),
            },
        )
        .await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bene_core::limit::Set;
    use bene_store::MemoryStore;

    #[tokio::test]
    async fn member_cannot_control() {
        let store = Arc::new(MemoryStore::new()) as Arc<dyn bene_store::Store>;
        let parties = Arc::new(Service {
            store: store.clone(),
            limits: Set::default_limits(),
        });
        let hub = Arc::new(LocalHub::new());
        let st = AppState {
            parties: parties.clone(),
            bus: hub.clone(),
            hub,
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