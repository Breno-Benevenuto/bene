mod apigw;
mod hub;

pub use apigw::ApiGatewayBroadcaster;
pub use hub::LocalHub;

use async_trait::async_trait;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Event {
    #[serde(rename = "type")]
    pub kind: String,
    pub data: serde_json::Value,
}

#[async_trait]
pub trait Broadcaster: Send + Sync {
    async fn broadcast(&self, party_code: &str, event: Event) -> Result<(), ()>;
}