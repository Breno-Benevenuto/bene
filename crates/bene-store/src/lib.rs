mod dynamo;
mod memory;

pub use dynamo::DynamoStore;
pub use memory::MemoryStore;

use async_trait::async_trait;
use bene_core::model::{Connection, Member, Party};
use bene_core::playback::PlaybackState;
use chrono::{DateTime, Utc};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("not found")]
    NotFound,
    #[error("exists")]
    Exists,
    #[error("full")]
    Full,
    #[error("nickname taken")]
    NickTaken,
    #[error("rate limited")]
    Rate,
    #[error("quota")]
    Quota,
    #[error("contention")]
    Throttled,
    #[error("aws: {0}")]
    Aws(String),
}

#[derive(Debug, Clone)]
pub struct LeaveOutcome {
    pub missing: bool,
    pub closed: bool,
    pub new_host: Option<String>,
}

#[async_trait]
pub trait Store: Send + Sync {
    async fn create(
        &self,
        party: Party,
        host: Member,
        max_per_day: usize,
        day_start: DateTime<Utc>,
    ) -> Result<(), StoreError>;

    async fn join(
        &self,
        member: Member,
        max_members: usize,
        now: DateTime<Utc>,
    ) -> Result<bool, StoreError>;

    async fn leave(&self, code: &str, session_id: &str) -> Result<LeaveOutcome, StoreError>;

    async fn get(
        &self,
        code: &str,
        now: DateTime<Utc>,
    ) -> Result<(Party, Vec<Member>), StoreError>;

    async fn allow_rate(&self, session_id: &str, now: DateTime<Utc>, max: usize)
        -> Result<(), StoreError>;

    async fn consume_monthly(
        &self,
        month: &str,
        max: usize,
        expires_at: DateTime<Utc>,
    ) -> Result<(), StoreError>;

    async fn put_connection(&self, c: Connection) -> Result<(), StoreError>;
    async fn delete_connection(&self, conn_id: &str) -> Result<(), StoreError>;
    async fn find_connection(&self, conn_id: &str) -> Result<Connection, StoreError>;
    async fn list_connections(&self, code: &str) -> Result<Vec<Connection>, StoreError>;

    async fn get_playback(&self, code: &str) -> Result<PlaybackState, StoreError>;

    async fn save_playback(&self, code: &str, playback: PlaybackState) -> Result<(), StoreError>;
}