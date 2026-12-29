mod error;
mod routes;

pub use routes::{router, AppState};

use aws_config::BehaviorVersion;
use aws_sdk_apigatewaymanagement::config::Builder as MgmtConfigBuilder;
use aws_sdk_apigatewaymanagement::Client as MgmtClient;
use aws_sdk_dynamodb::Client as DdbClient;
use bene_core::limit::Set;
use bene_party::Service;
use bene_realtime::{ApiGatewayBroadcaster, Broadcaster, LocalHub};
use bene_store::{DynamoStore, MemoryStore, Store};
use std::sync::Arc;

pub async fn state_from_env() -> AppState {
    let table = std::env::var("BENE_TABLE_NAME").ok();
    let hub = Arc::new(LocalHub::new());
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
    let bus: Arc<dyn Broadcaster> = if let Ok(endpoint) = std::env::var("BENE_WS_MANAGEMENT_ENDPOINT") {
        if !endpoint.is_empty() && std::env::var("BENE_TABLE_NAME").is_ok() {
            let cfg = aws_config::load_defaults(BehaviorVersion::latest()).await;
            let mgmt_conf = MgmtConfigBuilder::from(&cfg)
                .endpoint_url(endpoint)
                .build();
            let mgmt = MgmtClient::from_conf(mgmt_conf);
            Arc::new(ApiGatewayBroadcaster {
                client: mgmt,
                store: store.clone(),
            })
        } else {
            hub.clone() as Arc<dyn Broadcaster>
        }
    } else {
        hub.clone() as Arc<dyn Broadcaster>
    };
    AppState {
        parties,
        bus,
        hub,
    }
}