use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Metadados de uma faixa resolvida (ex.: via yt-dlp / YouTube).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub duration_secs: u32,
    pub original_query: String,
    pub webpage_url: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackState {
    #[serde(default)]
    pub current: Option<Track>,
    #[serde(default)]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub paused: bool,
    #[serde(default)]
    pub queue: Vec<Track>,
}

impl PlaybackState {
    pub fn start(&mut self, track: Track, now: DateTime<Utc>) {
        self.current = Some(track);
        self.started_at = Some(now);
        self.paused = false;
    }

    pub fn skip(&mut self) -> Option<Track> {
        if let Some(next) = self.queue.first().cloned() {
            self.queue.remove(0);
            self.current = Some(next);
            self.started_at = Some(Utc::now());
            self.paused = false;
            self.current.clone()
        } else {
            self.current = None;
            self.started_at = None;
            self.paused = false;
            None
        }
    }
}