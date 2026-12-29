use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Status {
    pub name: String,
    #[serde(rename = "playbackEnabled")]
    pub playback_enabled: bool,
    #[serde(rename = "searchConfigured")]
    pub search_configured: bool,
    pub limitation: String,
}

pub fn list() -> Vec<Status> {
    vec![
        Status {
            name: "spotify".into(),
            playback_enabled: false,
            search_configured: false,
            limitation: "A Web API do Spotify não entrega áudio para um player externo. Reprodução desabilitada.".into(),
        },
        Status {
            name: "youtube".into(),
            playback_enabled: false,
            search_configured: false,
            limitation: "As políticas da API do YouTube proíbem baixar ou separar áudio. Reprodução desabilitada.".into(),
        },
    ]
}