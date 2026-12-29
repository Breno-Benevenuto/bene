mod error;
mod playback_hub;
mod routes;

pub use playback_hub::PlaybackHub;
pub use routes::{router, AppState};

use aws_config::BehaviorVersion;
use aws_sdk_dynamodb::Client as DdbClient;
use bene_core::limit::Set;
use bene_party::Service;
use bene_store::{DynamoStore, MemoryStore, Store};
use std::sync::Arc;

pub async fn state_from_env() -> AppState {
    let table = std::env::var("BENE_TABLE_NAME").ok();
    let store: Arc<dyn Store> = if let Some(table) = table.filter(|t| !t.is_empty()) {
        let cfg = aws_config::load_defaults(BehaviorVersion::latest()).await;
        let client = DdbClient::new(&cfg);
        Arc::new(DynamoStore { client, table })
    } else {
        Arc::new(MemoryStore::new())
    };
    let parties = Arc::new(Service {
        store: store.clone(),
        limits: Set::default_limits(),
    });
    let playback = PlaybackHub::new(parties.clone());
    AppState { parties, playback }
}