use bene_core::playback::Track;
use bene_core::process;
use bene_core::tools;
use serde::Deserialize;
use std::collections::HashMap;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use thiserror::Error;

const RESOLVE_CACHE_MAX: usize = 128;

#[derive(Debug, Error)]
pub enum ResolveError {
    #[error("yt-dlp não encontrado no PATH — instale: winget install yt-dlp.yt-dlp")]
    NoYtDlp,
    #[error("nenhum resultado")]
    NoMatch,
    #[error("yt-dlp falhou: {0}")]
    Tool(String),
}

#[derive(Deserialize)]
struct YtJson {
    id: String,
    title: Option<String>,
    duration: Option<f64>,
    uploader: Option<String>,
    webpage_url: Option<String>,
}

fn resolve_cache() -> &'static Mutex<HashMap<String, Track>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Track>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cache_key(query: &str) -> String {
    let q = query.trim();
    if q.contains("://") {
        q.to_string()
    } else {
        q.to_lowercase()
    }
}

pub fn resolve_query(original: &str) -> Result<Track, ResolveError> {
    let q = original.trim();
    if q.is_empty() {
        return Err(ResolveError::NoMatch);
    }
    let key = cache_key(q);
    if let Some(hit) = resolve_cache().lock().ok().and_then(|m| m.get(&key).cloned()) {
        return Ok(hit);
    }
    let target = if q.contains("://") {
        q.to_string()
    } else {
        format!("ytsearch1:{q}")
    };
    let track = run_ytdlp(&target, q)?;
    if let Ok(mut guard) = resolve_cache().lock() {
        if guard.len() >= RESOLVE_CACHE_MAX {
            guard.clear();
        }
        guard.insert(key, track.clone());
    }
    Ok(track)
}

fn run_ytdlp(target: &str, original_query: &str) -> Result<Track, ResolveError> {
    let mut cmd = Command::new(tools::ytdlp());
    process::hide_console(&mut cmd);
    let out = cmd
        .args(["-j", "--no-playlist", "--no-warnings", target])
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ResolveError::NoYtDlp
            } else {
                ResolveError::Tool(e.to_string())
            }
        })?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(ResolveError::Tool(stderr.trim().to_string()));
    }
    let json: YtJson =
        serde_json::from_slice(&out.stdout).map_err(|e| ResolveError::Tool(e.to_string()))?;
    if json.id.is_empty() {
        return Err(ResolveError::NoMatch);
    }
    let id = json.id;
    Ok(Track {
        video_id: id.clone(),
        title: json.title.unwrap_or_else(|| "sem título".into()),
        artist: json.uploader.unwrap_or_default(),
        duration_secs: json.duration.unwrap_or(0.0).max(0.0) as u32,
        original_query: original_query.to_string(),
        webpage_url: json
            .webpage_url
            .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={id}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_key_normalizes_search_queries() {
        assert_eq!(cache_key("Foo Bar"), "foo bar");
        assert_eq!(
            cache_key("https://youtu.be/x"),
            "https://youtu.be/x"
        );
    }
}