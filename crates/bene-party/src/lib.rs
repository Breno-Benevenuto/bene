use bene_core::code::{self, CODE_LENGTH};
use bene_core::limit::Set;
use bene_core::model::{Connection, Member, Party, ROLE_HOST, ROLE_MEMBER};
use bene_core::playback::{PlaybackState, Track};
use bene_core::session::{valid_nickname, valid_session};
use bene_store::{LeaveOutcome, Store, StoreError};
use chrono::{DateTime, Datelike, Duration, Timelike, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use thiserror::Error;
use tracing::info;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PartyError {
    #[error("not found")]
    NotFound,
    #[error("forbidden")]
    Forbidden,
    #[error("full")]
    Full,
    #[error("limited")]
    Limited,
    #[error("invalid")]
    Invalid,
    #[error("nickname taken")]
    NickTaken,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MemberView {
    pub nickname: String,
    pub role: String,
    #[serde(rename = "self", skip_serializing_if = "Option::is_none")]
    pub self_member: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct View {
    pub code: String,
    #[serde(rename = "youAreHost")]
    pub you_are_host: bool,
    pub members: Vec<MemberView>,
    #[serde(default)]
    pub playback: PlaybackState,
}

pub struct Service {
    pub store: Arc<dyn Store>,
    pub limits: Set,
}

impl Service {
    pub fn limits(&self) -> Set {
        Set::merge(self.limits.clone())
    }

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    /// Mutações (control, play, join, …): cota mensal + rate de escrita.
    pub async fn gate_write(&self, session_id: &str) -> Result<(), PartyError> {
        if !valid_session(session_id) {
            return Err(PartyError::Invalid);
        }
        let now = Self::now();
        let lim = self.limits();
        self.store
            .allow_rate(session_id, now, lim.rate_per_minute)
            .await
            .map_err(map_store)?;
        let month = format!("{:04}-{:02}", now.year(), now.month());
        let month_end = (now + Duration::days(32))
            .with_day(1)
            .unwrap()
            .with_hour(0)
            .unwrap();
        self.store
            .consume_monthly(&month, lim.max_ops_per_month, month_end)
            .await
            .map_err(map_store)?;
        Ok(())
    }

    /// Leituras (`GET` party): bucket separado — `listen-daemon` faz poll frequente.
    pub async fn gate_read(&self, session_id: &str) -> Result<(), PartyError> {
        if !valid_session(session_id) {
            return Err(PartyError::Invalid);
        }
        let now = Self::now();
        let lim = self.limits();
        let key = format!("{session_id}:read");
        self.store
            .allow_rate(&key, now, lim.rate_per_minute_reads)
            .await
            .map_err(map_store)?;
        Ok(())
    }

    pub async fn create(&self, session_id: &str, nickname: &str) -> Result<View, PartyError> {
        let nickname = self.clean_nickname(nickname)?;
        self.gate_write(session_id).await?;
        let now = Self::now();
        let day_start = now.date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc();
        let lim = self.limits();
        for _ in 0..8 {
            let code = code::generate(CODE_LENGTH).map_err(|_| PartyError::Invalid)?;
            let code = code::normalize(&code);
            if !code::valid_code(&code) {
                return Err(PartyError::Invalid);
            }
            let party = Party {
                code: code.clone(),
                host_session_id: session_id.to_string(),
                created_at: now,
                expires_at: now + chrono::Duration::from_std(lim.party_ttl).unwrap(),
                member_count: 1,
            };
            let host = Member {
                party_code: code.clone(),
                session_id: session_id.to_string(),
                nickname: nickname.clone(),
                role: ROLE_HOST.to_string(),
                joined_at: now,
            };
            match self
                .store
                .create(party, host, lim.max_parties_per_day, day_start)
                .await
            {
                Ok(()) => {
                    info!(code = %code, "party.created");
                    return self.view(&code, session_id).await;
                }
                Err(StoreError::Exists) => continue,
                Err(e) => return Err(map_store(e)),
            }
        }
        Err(PartyError::Limited)
    }

    pub async fn join(
        &self,
        code: &str,
        session_id: &str,
        nickname: &str,
    ) -> Result<View, PartyError> {
        let code = code::normalize(code);
        if !code::valid_code(&code) {
            return Err(PartyError::Invalid);
        }
        let nickname = self.clean_nickname(nickname)?;
        self.gate_write(session_id).await?;
        let now = Self::now();
        let member = Member {
            party_code: code.clone(),
            session_id: session_id.to_string(),
            nickname,
            role: ROLE_MEMBER.to_string(),
            joined_at: now,
        };
        let already = self
            .store
            .join(member, self.limits().max_members, now)
            .await
            .map_err(map_store)?;
        if !already {
            info!(code = %code, "party.joined");
        }
        self.view(&code, session_id).await
    }

    pub async fn leave(&self, code: &str, session_id: &str) -> Result<LeaveOutcome, PartyError> {
        let code = code::normalize(code);
        if !code::valid_code(&code) {
            return Err(PartyError::Invalid);
        }
        self.gate_write(session_id).await?;
        let out = self.store.leave(&code, session_id).await.map_err(map_store)?;
        info!(code = %code, closed = out.closed, "party.left");
        Ok(out)
    }

    pub async fn get(&self, code: &str, session_id: &str) -> Result<View, PartyError> {
        let code = code::normalize(code);
        if !code::valid_code(&code) {
            return Err(PartyError::Invalid);
        }
        self.gate_read(session_id).await?;
        self.view(&code, session_id).await
    }

    pub async fn public_view(&self, code: &str) -> Result<View, PartyError> {
        let code = code::normalize(code);
        let (party, members) = self.store.get(&code, Self::now()).await.map_err(map_store)?;
        let playback = self
            .store
            .get_playback(&code)
            .await
            .unwrap_or_default();
        Ok(View {
            code: party.code,
            you_are_host: false,
            members: members
                .into_iter()
                .map(|m| MemberView {
                    nickname: m.nickname,
                    role: m.role,
                    self_member: None,
                })
                .collect(),
            playback,
        })
    }

    pub async fn enqueue_track(
        &self,
        code: &str,
        session_id: &str,
        track: Track,
    ) -> Result<View, PartyError> {
        let code = code::normalize(code);
        if !code::valid_code(&code) {
            return Err(PartyError::Invalid);
        }
        self.gate_write(session_id).await?;
        let view = self.view(&code, session_id).await?;
        let added_by = view
            .members
            .iter()
            .find(|m| m.self_member == Some(true))
            .map(|m| m.nickname.clone())
            .unwrap_or_else(|| "unknown".into());
        let mut pb = self.store.get_playback(&code).await.map_err(map_store)?;
        pb.enqueue(track, added_by);
        self.store
            .save_playback(&code, pb)
            .await
            .map_err(map_store)?;
        info!(code = %code, "playback.enqueued");
        self.view(&code, session_id).await
    }

    pub async fn start_track(
        &self,
        code: &str,
        session_id: &str,
        track: Track,
    ) -> Result<View, PartyError> {
        let code = code::normalize(code);
        if !code::valid_code(&code) {
            return Err(PartyError::Invalid);
        }
        self.gate_write(session_id).await?;
        let view = self.view(&code, session_id).await?;
        if !view.you_are_host {
            return Err(PartyError::Forbidden);
        }
        let mut pb = self.store.get_playback(&code).await.map_err(map_store)?;
        pb.start(track, Self::now());
        self.store
            .save_playback(&code, pb)
            .await
            .map_err(map_store)?;
        info!(code = %code, "playback.started");
        self.view(&code, session_id).await
    }

    pub async fn control(
        &self,
        code: &str,
        session_id: &str,
        action: &str,
    ) -> Result<View, PartyError> {
        let code = code::normalize(code);
        if !code::valid_code(&code) || !valid_action(action) {
            return Err(PartyError::Invalid);
        }
        self.gate_write(session_id).await?;
        let view = self.view(&code, session_id).await?;
        if !view.you_are_host {
            return Err(PartyError::Forbidden);
        }
        let mut pb = self.store.get_playback(&code).await.map_err(map_store)?;
        match action {
            "pause" => pb.pause_at(Self::now()),
            "resume" => pb.resume_from_position(Self::now()),
            "skip" => {
                let _ = pb.skip();
            }
            "stop" => {
                pb.current = None;
                pb.started_at = None;
                pb.paused = false;
                pb.paused_position_secs = None;
                pb.queue.clear();
            }
            "play" => {
                let _ = pb.start_queue_head_if_idle(Self::now());
            }
            _ => return Err(PartyError::Invalid),
        }
        self.store
            .save_playback(&code, pb)
            .await
            .map_err(map_store)?;
        info!(code = %code, action, "playback.control");
        self.view(&code, session_id).await
    }

    pub async fn connect(
        &self,
        code: &str,
        session_id: &str,
        conn_id: &str,
    ) -> Result<View, PartyError> {
        let code = code::normalize(code);
        if !code::valid_code(&code) || conn_id.is_empty() {
            return Err(PartyError::Invalid);
        }
        self.gate_write(session_id).await?;
        let view = self.view(&code, session_id).await?;
        let lim = self.limits();
        self.store
            .put_connection(Connection {
                party_code: code,
                conn_id: conn_id.to_string(),
                session_id: session_id.to_string(),
                expires_at: Self::now() + chrono::Duration::from_std(lim.party_ttl).unwrap(),
            })
            .await
            .map_err(map_store)?;
        Ok(view)
    }

    pub async fn disconnect(&self, conn_id: &str) -> Result<(), PartyError> {
        if conn_id.is_empty() {
            return Ok(());
        }
        let _ = self.store.delete_connection(conn_id).await;
        Ok(())
    }

    pub async fn host_session_for(&self, code: &str) -> Result<String, PartyError> {
        let (party, _) = self.store.get(code, Self::now()).await.map_err(map_store)?;
        Ok(party.host_session_id)
    }

    async fn view(&self, code: &str, session_id: &str) -> Result<View, PartyError> {
        let (party, members) = self.store.get(code, Self::now()).await.map_err(map_store)?;
        let mut found = false;
        let members = members
            .into_iter()
            .map(|m| {
                let self_ = m.session_id == session_id;
                if self_ {
                    found = true;
                }
                MemberView {
                    nickname: m.nickname,
                    role: m.role,
                    self_member: if self_ { Some(true) } else { None },
                }
            })
            .collect();
        if !found {
            return Err(PartyError::Forbidden);
        }
        let playback = self.store.get_playback(code).await.map_err(map_store)?;
        Ok(View {
            code: party.code,
            you_are_host: party.host_session_id == session_id,
            members,
            playback,
        })
    }

    fn clean_nickname(&self, nickname: &str) -> Result<String, PartyError> {
        let nickname = nickname.trim();
        if !valid_nickname(nickname, self.limits().max_nickname_runes) {
            return Err(PartyError::Invalid);
        }
        Ok(nickname.to_string())
    }
}

fn valid_action(action: &str) -> bool {
    matches!(
        action,
        "play" | "pause" | "resume" | "skip" | "stop"
    )
}

fn map_store(err: StoreError) -> PartyError {
    match err {
        StoreError::NotFound => PartyError::NotFound,
        StoreError::Full => PartyError::Full,
        StoreError::NickTaken => PartyError::NickTaken,
        StoreError::Rate | StoreError::Quota | StoreError::Throttled | StoreError::Exists => {
            PartyError::Limited
        }
    }
}

#[cfg(test)]
mod concurrent;

#[cfg(test)]
mod tests {
    use super::*;
    use bene_store::MemoryStore;

    fn track(id: &str) -> Track {
        Track {
            video_id: id.into(),
            title: id.into(),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn queue_fifo_skip_and_play_idle() {
        let store = Arc::new(MemoryStore::new()) as Arc<dyn Store>;
        let svc = Service {
            store,
            limits: Set::default_limits(),
        };
        let host = "aaaaaaaaaaaaaaaa";
        let guest = "bbbbbbbbbbbbbbbb";
        let v = svc.create(host, "Host").await.unwrap();
        svc.join(&v.code, guest, "Guest").await.unwrap();
        svc.enqueue_track(&v.code, guest, track("q1")).await.unwrap();
        svc.enqueue_track(&v.code, host, track("q2")).await.unwrap();
        let view = svc.get(&v.code, guest).await.unwrap();
        assert_eq!(view.playback.queue.len(), 2);
        assert_eq!(view.playback.queue[0].track.video_id, "q1");
        assert_eq!(view.playback.queue[0].added_by, "Guest");
        let view = svc.control(&v.code, host, "play").await.unwrap();
        let cur = view.playback.current.as_ref().unwrap();
        assert_eq!(cur.video_id, "q1");
        assert_eq!(view.playback.queue.len(), 1);
        let view = svc.control(&v.code, host, "skip").await.unwrap();
        assert_eq!(
            view.playback.current.as_ref().unwrap().video_id,
            "q2"
        );
        assert!(view.playback.queue.is_empty());
    }

    /// `listen-daemon` faz GET a cada ~2s; antes disso consumia o bucket de escrita e gerava 429 em `pause`.
    #[tokio::test]
    async fn read_polling_does_not_block_pause() {
        let store = Arc::new(MemoryStore::new()) as Arc<dyn Store>;
        let svc = Service {
            store,
            limits: Set {
                rate_per_minute: 15,
                rate_per_minute_reads: 200,
                ..Set::default_limits()
            },
        };
        let host = "aaaaaaaaaaaaaaaa";
        let v = svc.create(host, "Host").await.unwrap();
        svc.start_track(&v.code, host, track("live"))
            .await
            .unwrap();
        for _ in 0..35 {
            let view = svc.get(&v.code, host).await.unwrap();
            assert!(view.playback.current.is_some());
        }
        let view = svc.control(&v.code, host, "pause").await.unwrap();
        assert!(view.playback.paused);
    }

    #[tokio::test]
    async fn pause_resume_keeps_position() {
        let store = Arc::new(MemoryStore::new()) as Arc<dyn Store>;
        let svc = Service {
            store: store.clone(),
            limits: Set::default_limits(),
        };
        let host = "aaaaaaaaaaaaaaaa";
        let v = svc.create(host, "Host").await.unwrap();
        svc.start_track(&v.code, host, track("live"))
            .await
            .unwrap();
        let mut pb = store.get_playback(&v.code).await.unwrap();
        let t0 = chrono::Utc::now();
        pb.started_at = Some(t0);
        store.save_playback(&v.code, pb).await.unwrap();
        let pause_at = t0 + chrono::Duration::seconds(42);
        store
            .save_playback(
                &v.code,
                {
                    let mut pb = store.get_playback(&v.code).await.unwrap();
                    pb.pause_at(pause_at);
                    pb
                },
            )
            .await
            .unwrap();
        let view = svc.control(&v.code, host, "resume").await.unwrap();
        assert!(!view.playback.paused);
        let elapsed = view.playback.elapsed_secs(chrono::Utc::now());
        assert!(
            (40..=45).contains(&elapsed),
            "elapsed after resume {elapsed}"
        );
    }

    #[tokio::test]
    async fn member_can_enqueue_not_start() {
        let store = Arc::new(MemoryStore::new()) as Arc<dyn Store>;
        let svc = Service {
            store,
            limits: Set::default_limits(),
        };
        let host = "aaaaaaaaaaaaaaaa";
        let guest = "bbbbbbbbbbbbbbbb";
        let v = svc.create(host, "Host").await.unwrap();
        svc.join(&v.code, guest, "Guest").await.unwrap();
        svc.enqueue_track(&v.code, guest, track("x")).await.unwrap();
        assert!(matches!(
            svc.start_track(&v.code, guest, track("y")).await,
            Err(PartyError::Forbidden)
        ));
    }

    #[tokio::test]
    async fn host_transfer() {
        let store = Arc::new(MemoryStore::new()) as Arc<dyn Store>;
        let svc = Service {
            store,
            limits: Set::default_limits(),
        };
        let host = "aaaaaaaaaaaaaaaa";
        let member = "bbbbbbbbbbbbbbbb";
        let v = svc.create(host, "Host").await.unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        svc.join(&v.code, member, "Member").await.unwrap();
        svc.leave(&v.code, host).await.unwrap();
        let view = svc.get(&v.code, member).await.unwrap();
        assert!(view.you_are_host);
    }
}