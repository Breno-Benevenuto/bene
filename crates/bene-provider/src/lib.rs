mod resolve;

pub use resolve::{resolve_query, ResolveError};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Status {
    pub name: String,
    #[serde(rename = "playbackEnabled")]
    pub playback_enabled: bool,
    #[serde(rename = "searchConfigured")]
    pub search_configured: bool,
    pub limitation: String,
}

pub fn list() -> Vec<Status> {
    let ytdlp = bene_core::tools::ytdlp();
    let configured = bene_core::tools::executable_available(&ytdlp);
    vec![Status {
        name: "youtube-ytdlp".into(),
        playback_enabled: true,
        search_configured: configured,
        limitation: "Busca e stream via yt-dlp (mesmo modelo dos bots Discord). Requer yt-dlp no PATH.".into(),
    }]
}

fn command_exists(cmd: &str) -> bool {
    std::process::Command::new(cmd)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}