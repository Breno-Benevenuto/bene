use crate::{LeaveOutcome, Store, StoreError};
use async_trait::async_trait;
use bene_core::model::{Connection, Member, Party, ROLE_HOST, ROLE_MEMBER};
use bene_core::playback::PlaybackState;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use tokio::sync::Mutex;

struct PartyRec {
    party: Party,
    members: HashMap<String, Member>,
    nicks: HashMap<String, String>,
    playback: PlaybackState,
}

pub struct MemoryStore {
    inner: Mutex<Inner>,
}

struct Inner {
    parties: HashMap<String, PartyRec>,
    created: HashMap<String, Vec<DateTime<Utc>>>,
    rates: HashMap<String, (DateTime<Utc>, usize)>,
    usage: HashMap<String, usize>,
    connections: HashMap<String, Connection>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner {
                parties: HashMap::new(),
                created: HashMap::new(),
                rates: HashMap::new(),
                usage: HashMap::new(),
                connections: HashMap::new(),
            }),
        }
    }
}

#[async_trait]
impl Store for MemoryStore {
    async fn create(
        &self,
        party: Party,
        mut host: Member,
        max_per_day: usize,
        day_start: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        let mut g = self.inner.lock().await;
        if g.parties.contains_key(&party.code) {
            return Err(StoreError::Exists);
        }
        let times = g.created.entry(host.session_id.clone()).or_default();
        times.retain(|t| *t >= day_start);
        if times.len() >= max_per_day {
            return Err(StoreError::Quota);
        }
        times.push(party.created_at);
        host.role = ROLE_HOST.to_string();
        host.party_code = party.code.clone();
        let mut party = party;
        party.member_count = 1;
        let mut members = HashMap::new();
        members.insert(host.session_id.clone(), host.clone());
        let mut nicks = HashMap::new();
        nicks.insert(nick_key(&host.nickname), host.session_id.clone());
        g.parties.insert(
            party.code.clone(),
            PartyRec {
                party,
                members,
                nicks,
                playback: PlaybackState::default(),
            },
        );
        Ok(())
    }

    async fn join(
        &self,
        mut member: Member,
        max_members: usize,
        now: DateTime<Utc>,
    ) -> Result<bool, StoreError> {
        let mut g = self.inner.lock().await;
        let rec = g
            .parties
            .get_mut(&member.party_code)
            .ok_or(StoreError::NotFound)?;
        if now >= rec.party.expires_at {
            return Err(StoreError::NotFound);
        }
        if let Some(existing) = rec.members.get(&member.session_id) {
            let _ = existing;
            return Ok(true);
        }
        if rec.party.member_count >= max_members {
            return Err(StoreError::Full);
        }
        let key = nick_key(&member.nickname);
        if let Some(owner) = rec.nicks.get(&key) {
            if owner != &member.session_id {
                return Err(StoreError::NickTaken);
            }
        }
        member.role = ROLE_MEMBER.to_string();
        rec.members.insert(member.session_id.clone(), member.clone());
        rec.nicks.insert(key, member.session_id.clone());
        rec.party.member_count += 1;
        Ok(false)
    }

    async fn leave(&self, code: &str, session_id: &str) -> Result<LeaveOutcome, StoreError> {
        let mut g = self.inner.lock().await;
        let Some(rec) = g.parties.get_mut(code) else {
            return Ok(LeaveOutcome {
                missing: true,
                closed: false,
                new_host: None,
            });
        };
        let Some(member) = rec.members.remove(session_id) else {
            return Ok(LeaveOutcome {
                missing: true,
                closed: false,
                new_host: None,
            });
        };
        rec.nicks.remove(&nick_key(&member.nickname));
        rec.party.member_count -= 1;
        if rec.party.member_count == 0
            || (member.role == ROLE_HOST && rec.members.is_empty())
        {
            drop_party(&mut g, code);
            return Ok(LeaveOutcome {
                missing: false,
                closed: true,
                new_host: None,
            });
        }
        let mut out = LeaveOutcome {
            missing: false,
            closed: false,
            new_host: None,
        };
        if member.role == ROLE_HOST || rec.party.host_session_id == session_id {
            let next = oldest(&rec.members);
            let mut next = next.clone();
            next.role = ROLE_HOST.to_string();
            let nick = next.nickname.clone();
            rec.members.insert(next.session_id.clone(), next.clone());
            rec.party.host_session_id = next.session_id.clone();
            out.new_host = Some(nick);
        }
        Ok(out)
    }

    async fn get(
        &self,
        code: &str,
        now: DateTime<Utc>,
    ) -> Result<(Party, Vec<Member>), StoreError> {
        let g = self.inner.lock().await;
        let rec = g.parties.get(code).ok_or(StoreError::NotFound)?;
        if now >= rec.party.expires_at {
            return Err(StoreError::NotFound);
        }
        Ok((rec.party.clone(), rec.members.values().cloned().collect()))
    }

    async fn allow_rate(
        &self,
        session_id: &str,
        now: DateTime<Utc>,
        max: usize,
    ) -> Result<(), StoreError> {
        let mut g = self.inner.lock().await;
        let secs = now.timestamp();
        let window = DateTime::from_timestamp(secs - secs % 60, 0)
            .unwrap()
            .with_timezone(&Utc);
        let entry = g.rates.entry(session_id.to_string()).or_insert((window, 0));
        if entry.0 != window {
            *entry = (window, 0);
        }
        if entry.1 >= max {
            return Err(StoreError::Rate);
        }
        entry.1 += 1;
        Ok(())
    }

    async fn consume_monthly(
        &self,
        month: &str,
        max: usize,
        _expires_at: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        let mut g = self.inner.lock().await;
        let count = g.usage.entry(month.to_string()).or_insert(0);
        if *count >= max {
            return Err(StoreError::Quota);
        }
        *count += 1;
        Ok(())
    }

    async fn put_connection(&self, c: Connection) -> Result<(), StoreError> {
        let mut g = self.inner.lock().await;
        let stale: Vec<String> = g
            .connections
            .iter()
            .filter(|(id, x)| {
                x.party_code == c.party_code
                    && x.session_id == c.session_id
                    && **id != c.conn_id
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in stale {
            g.connections.remove(&id);
        }
        g.connections.insert(c.conn_id.clone(), c);
        Ok(())
    }

    async fn delete_connection(&self, conn_id: &str) -> Result<(), StoreError> {
        let mut g = self.inner.lock().await;
        g.connections.remove(conn_id);
        Ok(())
    }

    async fn find_connection(&self, conn_id: &str) -> Result<Connection, StoreError> {
        let g = self.inner.lock().await;
        g.connections
            .get(conn_id)
            .cloned()
            .ok_or(StoreError::NotFound)
    }

    async fn list_connections(&self, code: &str) -> Result<Vec<Connection>, StoreError> {
        let g = self.inner.lock().await;
        Ok(g.connections
            .values()
            .filter(|c| c.party_code == code)
            .cloned()
            .collect())
    }

    async fn get_playback(&self, code: &str) -> Result<PlaybackState, StoreError> {
        let g = self.inner.lock().await;
        let rec = g.parties.get(code).ok_or(StoreError::NotFound)?;
        Ok(rec.playback.clone())
    }

    async fn save_playback(&self, code: &str, playback: PlaybackState) -> Result<(), StoreError> {
        let mut g = self.inner.lock().await;
        let rec = g.parties.get_mut(code).ok_or(StoreError::NotFound)?;
        rec.playback = playback;
        Ok(())
    }
}

fn drop_party(g: &mut Inner, code: &str) {
    g.connections.retain(|_, c| c.party_code != code);
    g.parties.remove(code);
}

fn oldest(members: &HashMap<String, Member>) -> &Member {
    members
        .values()
        .min_by(|a, b| {
            a.joined_at
                .cmp(&b.joined_at)
                .then_with(|| a.session_id.cmp(&b.session_id))
        })
        .expect("non-empty members")
}

fn nick_key(nickname: &str) -> String {
    nickname
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}