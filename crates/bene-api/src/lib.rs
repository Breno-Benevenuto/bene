mod error;
mod playback_hub;
mod routes;

pub use playback_hub::PlaybackHub;
pub use routes::{router, AppState};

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
    let playback = PlaybackHub::new(parties.clone());
    AppState { parties, playback }
}