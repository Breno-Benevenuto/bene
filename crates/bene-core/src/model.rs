use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const ROLE_HOST: &str = "host";
pub const ROLE_MEMBER: &str = "member";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Party {
    pub code: String,
    pub host_session_id: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub member_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    pub party_code: String,
    pub session_id: String,
    pub nickname: String,
    pub role: String,
    pub joined_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Connection {
    pub party_code: String,
    pub conn_id: String,
    pub session_id: String,
    pub expires_at: DateTime<Utc>,
}