use crate::{LeaveOutcome, Store, StoreError};
use async_trait::async_trait;
use aws_sdk_dynamodb::types::AttributeValue;
use aws_sdk_dynamodb::Client;
use bene_core::model::{Connection, Member, Party, ROLE_HOST, ROLE_MEMBER};
use bene_core::playback::PlaybackState;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone)]
pub struct DynamoStore {
    pub client: Client,
    pub table: String,
}

#[derive(Serialize, Deserialize)]
struct PartyDoc {
    pk: String,
    sk: String,
    #[serde(default)]
    party: Party,
    #[serde(default)]
    members: HashMap<String, Member>,
    #[serde(default)]
    nicks: HashMap<String, String>,
    #[serde(default)]
    playback: PlaybackState,
    #[serde(default)]
    version: i64,
    #[serde(default)]
    expires_at: i64,
    #[serde(default)]
    entity: String,
    #[serde(default)]
    party_code: String,
    #[serde(default)]
    session_id: String,
    #[serde(default)]
    conn_id: String,
    #[serde(default)]
    count: i32,
    #[serde(default)]
    created_at: i64,
}

const SK_META: &str = "META";
const SK_CONN_PFX: &str = "CONN#";

fn pk_party(code: &str) -> String {
    format!("PARTY#{code}")
}

#[async_trait]
impl Store for DynamoStore {
    async fn create(
        &self,
        party: Party,
        mut host: Member,
        max_per_day: usize,
        day_start: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        self.check_create_quota(&host.session_id, max_per_day, day_start, party.created_at)
            .await?;
        host.role = ROLE_HOST.to_string();
        host.party_code = party.code.clone();
        let doc = PartyDoc {
            pk: pk_party(&party.code),
            sk: SK_META.to_string(),
            party: party.clone(),
            members: HashMap::from([(host.session_id.clone(), host.clone())]),
            nicks: HashMap::from([(nick_key(&host.nickname), host.session_id.clone())]),
            version: 1,
            expires_at: party.expires_at.timestamp(),
            entity: "party".into(),
            party_code: party.code.clone(),
            ..Default::default()
        };
        let item = to_item(&doc)?;
        self.client
            .put_item()
            .table_name(&self.table)
            .set_item(Some(item))
            .condition_expression("attribute_not_exists(pk)")
            .send()
            .await
            .map_err(map_aws)?;
        self.put_create_record(&host.session_id, &party.code, party.created_at)
            .await?;
        Ok(())
    }

    async fn join(
        &self,
        mut member: Member,
        max_members: usize,
        now: DateTime<Utc>,
    ) -> Result<bool, StoreError> {
        for _ in 0..5 {
            let mut doc = self.load_party(&member.party_code).await?;
            if now >= doc.party.expires_at {
                return Err(StoreError::NotFound);
            }
            if doc.members.contains_key(&member.session_id) {
                return Ok(true);
            }
            if doc.party.member_count >= max_members {
                return Err(StoreError::Full);
            }
            let key = nick_key(&member.nickname);
            if let Some(owner) = doc.nicks.get(&key) {
                if owner != &member.session_id {
                    return Err(StoreError::NickTaken);
                }
            }
            member.role = ROLE_MEMBER.to_string();
            doc.members.insert(member.session_id.clone(), member.clone());
            doc.nicks.insert(key, member.session_id.clone());
            doc.party.member_count += 1;
            let old = doc.version;
            doc.version += 1;
            if self.save_party(&doc, old).await? {
                return Ok(false);
            }
        }
        Err(StoreError::Throttled)
    }

    async fn leave(&self, code: &str, session_id: &str) -> Result<LeaveOutcome, StoreError> {
        for _ in 0..5 {
            let mut doc = match self.load_party(code).await {
                Err(StoreError::NotFound) => {
                    return Ok(LeaveOutcome {
                        missing: true,
                        closed: false,
                        new_host: None,
                    })
                }
                Err(e) => return Err(e),
                Ok(d) => d,
            };
            let Some(member) = doc.members.remove(session_id) else {
                return Ok(LeaveOutcome {
                    missing: true,
                    closed: false,
                    new_host: None,
                });
            };
            doc.nicks.remove(&nick_key(&member.nickname));
            doc.party.member_count -= 1;
            if doc.party.member_count == 0 {
                self.delete_party(code).await?;
                return Ok(LeaveOutcome {
                    missing: false,
                    closed: true,
                    new_host: None,
                });
            }
            let mut new_host = None;
            if member.role == ROLE_HOST || doc.party.host_session_id == session_id {
                let next = oldest(&doc.members).clone();
                let mut next = next;
                next.role = ROLE_HOST.to_string();
                new_host = Some(next.nickname.clone());
                doc.party.host_session_id = next.session_id.clone();
                doc.members.insert(next.session_id.clone(), next);
            }
            let old = doc.version;
            doc.version += 1;
            if self.save_party(&doc, old).await? {
                return Ok(LeaveOutcome {
                    missing: false,
                    closed: false,
                    new_host,
                });
            }
        }
        Err(StoreError::Throttled)
    }

    async fn get(
        &self,
        code: &str,
        now: DateTime<Utc>,
    ) -> Result<(Party, Vec<Member>), StoreError> {
        let doc = self.load_party(code).await?;
        if now >= doc.party.expires_at {
            return Err(StoreError::NotFound);
        }
        Ok((doc.party, doc.members.into_values().collect()))
    }

    async fn allow_rate(
        &self,
        session_id: &str,
        now: DateTime<Utc>,
        max: usize,
    ) -> Result<(), StoreError> {
        let secs = now.timestamp();
        let window = DateTime::from_timestamp(secs - secs % 60, 0).unwrap();
        let sk = format!("RATE#{}", window.format("%Y%m%d%H%M"));
        let res = self
            .client
            .update_item()
            .table_name(&self.table)
            .key("pk", AttributeValue::S(format!("SESSION#{session_id}")))
            .key("sk", AttributeValue::S(sk))
            .update_expression("SET #e = :e, expiresAt = :ttl ADD #c :one")
            .expression_attribute_names("#e", "entity")
            .expression_attribute_names("#c", "count")
            .expression_attribute_values(":e", AttributeValue::S("rate".into()))
            .expression_attribute_values(
                ":ttl",
                AttributeValue::N((window.timestamp() + 120).to_string()),
            )
            .expression_attribute_values(":one", AttributeValue::N("1".into()))
            .expression_attribute_values(":max", AttributeValue::N(max.to_string()))
            .condition_expression("attribute_not_exists(#c) OR #c < :max")
            .send()
            .await;
        match res {
            Ok(_) => Ok(()),
            Err(e) if conditional_failed(&e) => Err(StoreError::Rate),
            Err(e) => Err(map_aws(e)),
        }
    }

    async fn consume_monthly(
        &self,
        month: &str,
        max: usize,
        expires_at: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        let res = self
            .client
            .update_item()
            .table_name(&self.table)
            .key("pk", AttributeValue::S(format!("QUOTA#{month}")))
            .key("sk", AttributeValue::S("OPS".into()))
            .update_expression("SET #e = :e, expiresAt = :ttl ADD #c :one")
            .expression_attribute_names("#e", "entity")
            .expression_attribute_names("#c", "count")
            .expression_attribute_values(":e", AttributeValue::S("quota".into()))
            .expression_attribute_values(
                ":ttl",
                AttributeValue::N(expires_at.timestamp().to_string()),
            )
            .expression_attribute_values(":one", AttributeValue::N("1".into()))
            .expression_attribute_values(":max", AttributeValue::N(max.to_string()))
            .condition_expression("attribute_not_exists(#c) OR #c < :max")
            .send()
            .await;
        match res {
            Ok(_) => Ok(()),
            Err(e) if conditional_failed(&e) => Err(StoreError::Quota),
            Err(e) => Err(map_aws(e)),
        }
    }

    async fn put_connection(&self, c: Connection) -> Result<(), StoreError> {
        for old in self.list_connections(&c.party_code).await? {
            if old.session_id == c.session_id && old.conn_id != c.conn_id {
                let _ = self.delete_connection(&old.conn_id).await;
            }
        }
        let row = PartyDoc {
            pk: pk_party(&c.party_code),
            sk: format!("{SK_CONN_PFX}{}", c.conn_id),
            entity: "conn".into(),
            party_code: c.party_code.clone(),
            session_id: c.session_id.clone(),
            conn_id: c.conn_id.clone(),
            expires_at: c.expires_at.timestamp(),
            ..Default::default()
        };
        put_doc(&self.client, &self.table, &row).await?;
        let index = PartyDoc {
            pk: format!("CONN#{}", c.conn_id),
            sk: SK_META.into(),
            entity: "conn".into(),
            party_code: c.party_code,
            session_id: c.session_id,
            conn_id: c.conn_id,
            expires_at: c.expires_at.timestamp(),
            ..Default::default()
        };
        put_doc(&self.client, &self.table, &index).await
    }

    async fn delete_connection(&self, conn_id: &str) -> Result<(), StoreError> {
        let found = match self.find_connection(conn_id).await {
            Err(StoreError::NotFound) => return Ok(()),
            other => other?,
        };
        let _ = self
            .client
            .delete_item()
            .table_name(&self.table)
            .key("pk", AttributeValue::S(format!("CONN#{conn_id}")))
            .key("sk", AttributeValue::S(SK_META.into()))
            .send()
            .await;
        let _ = self
            .client
            .delete_item()
            .table_name(&self.table)
            .key("pk", AttributeValue::S(pk_party(&found.party_code)))
            .key(
                "sk",
                AttributeValue::S(format!("{SK_CONN_PFX}{conn_id}")),
            )
            .send()
            .await;
        Ok(())
    }

    async fn find_connection(&self, conn_id: &str) -> Result<Connection, StoreError> {
        let out = self
            .client
            .get_item()
            .table_name(&self.table)
            .key("pk", AttributeValue::S(format!("CONN#{conn_id}")))
            .key("sk", AttributeValue::S(SK_META.into()))
            .send()
            .await
            .map_err(map_aws)?;
        let item = out.item.ok_or(StoreError::NotFound)?;
        let doc: PartyDoc = from_item(item)?;
        Ok(Connection {
            party_code: doc.party_code,
            conn_id: doc.conn_id,
            session_id: doc.session_id,
            expires_at: DateTime::from_timestamp(doc.expires_at, 0)
                .unwrap()
                .with_timezone(&Utc),
        })
    }

    async fn list_connections(&self, code: &str) -> Result<Vec<Connection>, StoreError> {
        let out = self
            .client
            .query()
            .table_name(&self.table)
            .key_condition_expression("pk = :pk AND begins_with(sk, :pfx)")
            .expression_attribute_values(":pk", AttributeValue::S(pk_party(code)))
            .expression_attribute_values(":pfx", AttributeValue::S(SK_CONN_PFX.into()))
            .send()
            .await
            .map_err(map_aws)?;
        let mut list = Vec::new();
        for item in out.items.unwrap_or_default() {
            let doc: PartyDoc = from_item(item)?;
            list.push(Connection {
                party_code: doc.party_code,
                conn_id: doc.conn_id,
                session_id: doc.session_id,
                expires_at: DateTime::from_timestamp(doc.expires_at, 0)
                    .unwrap()
                    .with_timezone(&Utc),
            });
        }
        Ok(list)
    }

    async fn get_playback(&self, code: &str) -> Result<PlaybackState, StoreError> {
        let doc = self.load_party(code).await?;
        Ok(doc.playback)
    }

    async fn save_playback(&self, code: &str, playback: PlaybackState) -> Result<(), StoreError> {
        for _ in 0..5 {
            let mut doc = self.load_party(code).await?;
            doc.playback = playback.clone();
            let old = doc.version;
            doc.version += 1;
            if self.save_party(&doc, old).await? {
                return Ok(());
            }
        }
        Err(StoreError::Throttled)
    }
}

impl DynamoStore {
    async fn load_party(&self, code: &str) -> Result<PartyDoc, StoreError> {
        let out = self
            .client
            .get_item()
            .table_name(&self.table)
            .key("pk", AttributeValue::S(pk_party(code)))
            .key("sk", AttributeValue::S(SK_META.into()))
            .send()
            .await
            .map_err(map_aws)?;
        let item = out.item.ok_or(StoreError::NotFound)?;
        from_item(item)
    }

    async fn save_party(&self, doc: &PartyDoc, old_version: i64) -> Result<bool, StoreError> {
        let item = to_item(doc)?;
        let res = self
            .client
            .put_item()
            .table_name(&self.table)
            .set_item(Some(item))
            .condition_expression("#v = :old")
            .expression_attribute_names("#v", "version")
            .expression_attribute_values(":old", AttributeValue::N(old_version.to_string()))
            .send()
            .await;
        match res {
            Ok(_) => Ok(true),
            Err(e) if conditional_failed(&e) => Ok(false),
            Err(e) => Err(map_aws(e)),
        }
    }

    async fn delete_party(&self, code: &str) -> Result<(), StoreError> {
        let out = self
            .client
            .query()
            .table_name(&self.table)
            .key_condition_expression("pk = :pk")
            .expression_attribute_values(":pk", AttributeValue::S(pk_party(code)))
            .send()
            .await
            .map_err(map_aws)?;
        for item in out.items.unwrap_or_default() {
            let pk = item.get("pk").and_then(|v| v.as_s().ok()).cloned();
            let sk = item.get("sk").and_then(|v| v.as_s().ok()).cloned();
            if let (Some(pk), Some(sk)) = (pk, sk) {
                if let Some(id) = sk.strip_prefix(SK_CONN_PFX) {
                    let _ = self
                        .client
                        .delete_item()
                        .table_name(&self.table)
                        .key("pk", AttributeValue::S(format!("CONN#{id}")))
                        .key("sk", AttributeValue::S(SK_META.into()))
                        .send()
                        .await;
                }
                let _ = self
                    .client
                    .delete_item()
                    .table_name(&self.table)
                    .key("pk", AttributeValue::S(pk))
                    .key("sk", AttributeValue::S(sk))
                    .send()
                    .await;
            }
        }
        Ok(())
    }

    async fn check_create_quota(
        &self,
        session_id: &str,
        max_per_day: usize,
        day_start: DateTime<Utc>,
        _at: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        let out = self
            .client
            .query()
            .table_name(&self.table)
            .key_condition_expression("pk = :pk AND begins_with(sk, :pfx)")
            .expression_attribute_values(":pk", AttributeValue::S(format!("SESSION#{session_id}")))
            .expression_attribute_values(":pfx", AttributeValue::S("CREATE#".into()))
            .send()
            .await
            .map_err(map_aws)?;
        let mut count = 0;
        for item in out.items.unwrap_or_default() {
            let doc: PartyDoc = from_item(item).unwrap_or_default();
            if doc.created_at >= day_start.timestamp() {
                count += 1;
            }
        }
        if count >= max_per_day {
            return Err(StoreError::Quota);
        }
        Ok(())
    }

    async fn put_create_record(
        &self,
        session_id: &str,
        code: &str,
        at: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        let row = PartyDoc {
            pk: format!("SESSION#{session_id}"),
            sk: format!("CREATE#{}#{code}", at.timestamp_nanos_opt().unwrap_or(0)),
            entity: "create".into(),
            party_code: code.to_string(),
            created_at: at.timestamp(),
            expires_at: (at + chrono::Duration::hours(48)).timestamp(),
            ..Default::default()
        };
        put_doc(&self.client, &self.table, &row).await
    }
}

impl Default for PartyDoc {
    fn default() -> Self {
        Self {
            pk: String::new(),
            sk: String::new(),
            party: Party {
                code: String::new(),
                host_session_id: String::new(),
                created_at: Utc::now(),
                expires_at: Utc::now(),
                member_count: 0,
            },
            members: HashMap::new(),
            nicks: HashMap::new(),
            playback: PlaybackState::default(),
            version: 0,
            expires_at: 0,
            entity: String::new(),
            party_code: String::new(),
            session_id: String::new(),
            conn_id: String::new(),
            count: 0,
            created_at: 0,
        }
    }
}

fn oldest(members: &HashMap<String, Member>) -> &Member {
    members.values().min_by(|a, b| {
        a.joined_at
            .cmp(&b.joined_at)
            .then_with(|| a.session_id.cmp(&b.session_id))
    }).expect("members")
}

fn nick_key(nickname: &str) -> String {
    nickname
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn map_aws<E: std::fmt::Display>(e: E) -> StoreError {
    StoreError::Aws(e.to_string())
}

fn conditional_failed<E: std::fmt::Display>(e: &E) -> bool {
    e.to_string().contains("ConditionalCheckFailed")
}

async fn put_doc(client: &Client, table: &str, doc: &PartyDoc) -> Result<(), StoreError> {
    let item = to_item(doc)?;
    client
        .put_item()
        .table_name(table)
        .set_item(Some(item))
        .send()
        .await
        .map_err(map_aws)?;
    Ok(())
}

fn to_item(doc: &PartyDoc) -> Result<HashMap<String, AttributeValue>, StoreError> {
    let json = serde_json::to_value(doc).map_err(|e| StoreError::Aws(e.to_string()))?;
    let mut item = HashMap::new();
    if let serde_json::Value::Object(map) = json {
        for (k, v) in map {
            if let Some(av) = json_to_av(&v) {
                item.insert(k, av);
            }
        }
    }
    Ok(item)
}

fn from_item(item: HashMap<String, AttributeValue>) -> Result<PartyDoc, StoreError> {
    let mut map = serde_json::Map::new();
    for (k, v) in item {
        map.insert(k, av_to_json(&v));
    }
    serde_json::from_value(serde_json::Value::Object(map)).map_err(|e| StoreError::Aws(e.to_string()))
}

fn json_to_av(v: &serde_json::Value) -> Option<AttributeValue> {
    match v {
        serde_json::Value::String(s) => Some(AttributeValue::S(s.clone())),
        serde_json::Value::Number(n) => Some(AttributeValue::N(n.to_string())),
        serde_json::Value::Bool(b) => Some(AttributeValue::Bool(*b)),
        serde_json::Value::Object(o) => {
            let mut m = HashMap::new();
            for (k, val) in o {
                if let Some(av) = json_to_av(val) {
                    m.insert(k.clone(), av);
                }
            }
            Some(AttributeValue::M(m))
        }
        serde_json::Value::Array(arr) if !arr.is_empty() => {
            Some(AttributeValue::L(arr.iter().filter_map(json_to_av).collect()))
        }
        _ => None,
    }
}

fn av_to_json(v: &AttributeValue) -> serde_json::Value {
    match v {
        AttributeValue::S(s) => serde_json::Value::String(s.clone()),
        AttributeValue::N(n) => serde_json::Number::from_f64(n.parse().unwrap_or(0.0))
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null),
        AttributeValue::Bool(b) => serde_json::Value::Bool(*b),
        AttributeValue::M(m) => {
            let mut o = serde_json::Map::new();
            for (k, val) in m {
                o.insert(k.clone(), av_to_json(val));
            }
            serde_json::Value::Object(o)
        }
        AttributeValue::L(l) => serde_json::Value::Array(l.iter().map(av_to_json).collect()),
        _ => serde_json::Value::Null,
    }
}