use bene_core::playback::PlaybackState;
use chrono::Utc;
use bene_party::{PartyError, Service};
use bene_playback::stream::AudioPump;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, RwLock};
use tokio::task::JoinHandle;

struct PartyPlayback {
    video_id: String,
    pump: Arc<AudioPump>,
    advance_timer: JoinHandle<()>,
}

pub struct PlaybackHub {
    parties: Arc<Service>,
    active: RwLock<HashMap<String, PartyPlayback>>,
    advance_tx: mpsc::UnboundedSender<(String, PlaybackState)>,
}

impl PlaybackHub {
    pub fn new(parties: Arc<Service>) -> Arc<Self> {
        let (advance_tx, mut advance_rx) = mpsc::unbounded_channel();
        let hub = Arc::new(Self {
            parties,
            active: RwLock::new(HashMap::new()),
            advance_tx,
        });
        let worker = Arc::clone(&hub);
        tokio::spawn(async move {
            while let Some((code, pb)) = advance_rx.recv().await {
                worker.apply(&code, &pb).await;
            }
        });
        hub
    }

    pub async fn sync(self: &Arc<Self>, code: &str, pb: &PlaybackState) {
        self.apply(code, pb).await;
    }

    async fn apply(self: &Arc<Self>, code: &str, pb: &PlaybackState) {
        if pb.current.is_none() || pb.paused {
            self.stop(code).await;
            return;
        }
        let Some(track) = pb.current.as_ref() else {
            self.stop(code).await;
            return;
        };
        {
            let map = self.active.read().await;
            if let Some(cur) = map.get(code) {
                if cur.video_id == track.video_id {
                    return;
                }
            }
        }
        self.stop(code).await;
        let offset_secs = pb.elapsed_secs(Utc::now());
        let Ok(pump) = AudioPump::spawn(&track.webpage_url, offset_secs) else {
            tracing::warn!(code, "playback.pump.spawn_failed");
            return;
        };
        if offset_secs > 0 {
            tracing::info!(code, offset_secs, "playback.pump.offset");
        }
        let pump = Arc::new(pump);

        let elapsed = pb.elapsed_secs(Utc::now());
        let total = track.duration_secs.max(1);
        let wait_secs = total.saturating_sub(elapsed).max(1) as u64;

        let parties = self.parties.clone();
        let advance_tx = self.advance_tx.clone();
        let code_adv = code.to_string();
        let advance_timer = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(wait_secs)).await;
            if let Ok(host) = parties.host_session_for(&code_adv).await {
                match parties.control(&code_adv, &host, "skip").await {
                    Ok(view) => {
                        if view.playback.current.is_some() {
                            tracing::info!(code = %code_adv, "playback.auto_skip");
                            let _ = advance_tx.send((code_adv, view.playback));
                        }
                    }
                    Err(PartyError::NotFound) | Err(PartyError::Forbidden) => {}
                    Err(e) => tracing::warn!(error = ?e, "playback.auto_skip_failed"),
                }
            }
        });

        let mut map = self.active.write().await;
        map.insert(
            code.to_string(),
            PartyPlayback {
                video_id: track.video_id.clone(),
                pump,
                advance_timer,
            },
        );
    }

    pub async fn subscribe(&self, code: &str) -> Option<tokio::sync::broadcast::Receiver<Vec<u8>>> {
        let map = self.active.read().await;
        map.get(code).map(|p| p.pump.subscribe())
    }

    async fn stop(&self, code: &str) {
        let mut map = self.active.write().await;
        if let Some(cur) = map.remove(code) {
            cur.advance_timer.abort();
            drop(cur.pump);
        }
    }
}