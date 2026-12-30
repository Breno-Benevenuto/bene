use std::path::{Path, PathBuf};
use std::process::Command;

pub fn tools_dir_display() -> String {
    tools_dir().display().to_string()
}

/// Pasta de binários empacotados (ex.: `.tools/` na raiz do deploy).
fn tools_dir() -> PathBuf {
    std::env::var("BENE_TOOLS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(".tools"))
}

fn exe_ext() -> &'static str {
    if cfg!(windows) {
        ".exe"
    } else {
        ""
    }
}

/// Resolve executável: env → `.tools/` → PATH (nome só).
pub fn resolve_executable(base: &str, env_var: &str) -> PathBuf {
    if let Ok(p) = std::env::var(env_var) {
        let p = PathBuf::from(p);
        if p.is_file() {
            return p;
        }
    }
    let dir = tools_dir();
    let flat = dir.join(format!("{base}{}", exe_ext()));
    if flat.is_file() {
        return flat;
    }
    let in_ffmpeg = dir
        .join("ffmpeg")
        .join("bin")
        .join(format!("{base}{}", exe_ext()));
    if in_ffmpeg.is_file() {
        return in_ffmpeg;
    }
    PathBuf::from(format!("{base}{}", exe_ext()))
}

pub fn ytdlp() -> PathBuf {
    resolve_executable("yt-dlp", "BENE_YTDLP")
}

pub fn ffplay() -> PathBuf {
    resolve_executable("ffplay", "BENE_FFPLAY")
}

pub fn executable_available(path: &Path) -> bool {
    if path.components().count() > 1 || path.is_absolute() {
        return path.is_file();
    }
    let name = path.to_string_lossy();
    Command::new(&*name)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
        || Command::new(&*name)
            .arg("-version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
}

/// Falha rápido no `bene-server` se ferramentas obrigatórias não existirem.
pub fn require_server_playback_tools() -> Result<(), String> {
    let ytdlp = ytdlp();
    let ffplay = ffplay();
    let mut missing = Vec::new();
    if !executable_available(&ytdlp) {
        missing.push(format!("yt-dlp (tentado: {})", ytdlp.display()));
    }
    if !executable_available(&ffplay) {
        missing.push(format!("ffplay/ffmpeg (tentado: {})", ffplay.display()));
    }
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "Ferramentas de áudio ausentes:\n  - {}\n\n\
         Instale no PATH ou rode scripts/setup-tools.ps1 (Windows) / scripts/setup-tools.sh (Linux)\n\
         ou defina BENE_TOOLS_DIR apontando para a pasta com os binários.",
        missing.join("\n  - ")
    ))
}