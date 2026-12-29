use bene_core::playback::PlaybackState;
use bene_playback::stream::AudioPump;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
struct PartyStream {
    video_id: String,
    pump: Arc<AudioPump>,
}

pub struct StreamHub {
    parties: RwLock<HashMap<String, PartyStream>>,
}

impl Default for StreamHub {
    fn default() -> Self {
        Self {
            parties: RwLock::new(HashMap::new()),
        }
    }
}

impl StreamHub {
    pub fn new() -> Self {
        Self::default()
    }

    /// Alinha o encoder com o estado persistido da party.
    pub async fn sync(&self, code: &str, pb: &PlaybackState) {
        let mut map = self.parties.write().await;
        if pb.current.is_none() || pb.paused {
            map.remove(code);
            return;
        }
        let Some(track) = pb.current.as_ref() else {
            map.remove(code);
            return;
        };
        if let Some(cur) = map.get(code) {
            if cur.video_id == track.video_id {
                return;
            }
        }
        let Ok(pump) = AudioPump::spawn(&track.webpage_url) else {
            map.remove(code);
            return;
        };
        map.insert(
            code.to_string(),
            PartyStream {
                video_id: track.video_id.clone(),
                pump: Arc::new(pump),
            },
        );
    }

    pub async fn subscribe(&self, code: &str) -> Option<tokio::sync::broadcast::Receiver<Vec<u8>>> {
        let map = self.parties.read().await;
        map.get(code).map(|p| p.pump.subscribe())
    }
}