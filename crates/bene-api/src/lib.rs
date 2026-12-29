mod error;
mod routes;
mod stream_hub;

pub use routes::{router, AppState};
pub use stream_hub::StreamHub;

use bene_core::limit::Set;
use bene_party::Service;
use bene_store::{MemoryStore, Store};
use std::sync::Arc;

pub fn state_from_env() -> AppState {
    let store: Arc<dyn Store> = Arc::new(MemoryStore::new());
    let parties = Arc::new(Service {
        store: store.clone(),
        limits: Set::default_limits(),
    });
    AppState {
        parties,
        streams: Arc::new(StreamHub::new()),
    }
}