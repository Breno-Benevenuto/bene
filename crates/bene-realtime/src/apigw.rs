use crate::{Broadcaster, Event};
use async_trait::async_trait;
use aws_sdk_apigatewaymanagement::Client;
use bene_store::Store;
use std::sync::Arc;

pub struct ApiGatewayBroadcaster {
    pub client: Client,
    pub store: Arc<dyn Store>,
}

#[async_trait]
impl Broadcaster for ApiGatewayBroadcaster {
    async fn broadcast(&self, party_code: &str, event: Event) -> Result<(), ()> {
        let body = serde_json::to_vec(&event).map_err(|_| ())?;
        let conns = self.store.list_connections(party_code).await.map_err(|_| ())?;
        for c in conns {
            if let Err(e) = self
                .client
                .post_to_connection()
                .connection_id(&c.conn_id)
                .data(body.clone().into())
                .send()
                .await
            {
                if e.to_string().contains("GoneException") {
                    let _ = self.store.delete_connection(&c.conn_id).await;
                }
            }
        }
        Ok(())
    }
}