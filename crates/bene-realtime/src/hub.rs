use crate::{Broadcaster, Event};
use async_trait::async_trait;
use axum::extract::ws::{Message, WebSocket};
use futures::{SinkExt, StreamExt};
use std::collections::HashMap;
use tokio::sync::{mpsc, Mutex};

pub struct LocalHub {
    clients: Mutex<HashMap<String, (String, mpsc::Sender<Message>)>>,
}

impl LocalHub {
    pub fn new() -> Self {
        Self {
            clients: Mutex::new(HashMap::new()),
        }
    }

    pub async fn attach(
        &self,
        party_code: String,
        conn_id: String,
        mut socket: WebSocket,
        greeting: Option<String>,
    ) {
        let (tx, mut rx) = mpsc::channel::<Message>(16);
        self.clients
            .lock()
            .await
            .insert(conn_id.clone(), (party_code, tx));
        let (mut sink, mut stream) = socket.split();
        if let Some(text) = greeting {
            let _ = sink.send(Message::Text(text)).await;
        }
        let send_task = tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                if sink.send(msg).await.is_err() {
                    break;
                }
            }
        });
        while let Some(Ok(_)) = stream.next().await {}
        send_task.abort();
        self.clients.lock().await.remove(&conn_id);
    }
}

#[async_trait]
impl Broadcaster for LocalHub {
    async fn broadcast(&self, party_code: &str, event: Event) -> Result<(), ()> {
        let body = serde_json::to_string(&event).map_err(|_| ())?;
        let msg = Message::Text(body);
        let g = self.clients.lock().await;
        for (_, (party, tx)) in g.iter() {
            if party == party_code {
                let _ = tx.send(msg.clone()).await;
            }
        }
        Ok(())
    }
}