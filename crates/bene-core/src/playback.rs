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
pub struct QueueItem {
    pub track: Track,
    pub added_by: String,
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
    /// Posição congelada no servidor quando `paused` (segundos desde o início da faixa).
    #[serde(default)]
    pub paused_position_secs: Option<u32>,
    #[serde(default)]
    pub queue: Vec<QueueItem>,
}

impl PlaybackState {
    pub fn elapsed_secs(&self, now: DateTime<Utc>) -> u32 {
        if self.paused {
            return self.paused_position_secs.unwrap_or(0);
        }
        let Some(started) = self.started_at else {
            return 0;
        };
        (now - started).num_seconds().max(0) as u32
    }

    pub fn pause_at(&mut self, now: DateTime<Utc>) {
        self.paused_position_secs = Some(self.elapsed_secs(now));
        self.paused = true;
    }

    pub fn resume_from_position(&mut self, now: DateTime<Utc>) {
        let pos = self.paused_position_secs.unwrap_or(0);
        self.started_at = Some(now - chrono::Duration::seconds(pos as i64));
        self.paused_position_secs = None;
        self.paused = false;
    }

    pub fn start(&mut self, track: Track, now: DateTime<Utc>) {
        self.current = Some(track);
        self.started_at = Some(now);
        self.paused = false;
        self.paused_position_secs = None;
    }

    pub fn enqueue(&mut self, track: Track, added_by: String) {
        self.queue.push(QueueItem { track, added_by });
    }

    /// Remove queue head and start it when nothing is playing (`control/play`).
    pub fn start_queue_head_if_idle(&mut self, now: DateTime<Utc>) -> Option<Track> {
        if self.current.is_some() {
            return self.current.clone();
        }
        let item = self.queue.first()?;
        let track = item.track.clone();
        self.queue.remove(0);
        self.start(track.clone(), now);
        Some(track)
    }

    pub fn skip(&mut self) -> Option<Track> {
        if let Some(item) = self.queue.first() {
            let next = item.track.clone();
            self.queue.remove(0);
            self.current = Some(next.clone());
            self.started_at = Some(Utc::now());
            self.paused = false;
            self.paused_position_secs = None;
            Some(next)
        } else {
            self.current = None;
            self.started_at = None;
            self.paused = false;
            self.paused_position_secs = None;
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_track(id: &str) -> Track {
        Track {
            video_id: id.into(),
            title: format!("title-{id}"),
            ..Default::default()
        }
    }

    #[test]
    fn fifo_enqueue_and_skip() {
        let mut pb = PlaybackState::default();
        pb.enqueue(sample_track("a"), "alice".into());
        pb.enqueue(sample_track("b"), "bob".into());
        assert_eq!(pb.queue.len(), 2);
        pb.start(sample_track("live"), Utc::now());
        let next = pb.skip().unwrap();
        assert_eq!(next.video_id, "a");
        assert_eq!(pb.queue.len(), 1);
        assert_eq!(pb.queue[0].track.video_id, "b");
    }

    #[test]
    fn pause_freezes_position() {
        let mut pb = PlaybackState::default();
        let t0 = Utc::now();
        pb.start(sample_track("x"), t0);
        let t1 = t0 + chrono::Duration::seconds(90);
        pb.pause_at(t1);
        assert!(pb.paused);
        assert_eq!(pb.paused_position_secs, Some(90));
        let t2 = t1 + chrono::Duration::seconds(60);
        assert_eq!(pb.elapsed_secs(t2), 90);
        pb.resume_from_position(t2);
        assert!(!pb.paused);
        assert_eq!(pb.elapsed_secs(t2), 90);
    }

    #[test]
    fn start_head_when_idle() {
        let mut pb = PlaybackState::default();
        pb.enqueue(sample_track("a"), "u".into());
        let now = Utc::now();
        let t = pb.start_queue_head_if_idle(now).unwrap();
        assert_eq!(t.video_id, "a");
        assert!(pb.queue.is_empty());
        assert_eq!(pb.current.as_ref().unwrap().video_id, "a");
    }
}