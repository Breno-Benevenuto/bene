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

pub fn ffmpeg() -> PathBuf {
    resolve_executable("ffmpeg", "BENE_FFMPEG")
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

/// Oracle / nuvem: só **yt-dlp** no servidor (stream HTTP). ffplay fica no PC do CLI.
pub fn require_server_playback_tools() -> Result<(), String> {
    let ytdlp = ytdlp();
    if !executable_available(&ytdlp) {
        return Err(format!(
            "yt-dlp ausente no servidor (tentado: {}).\n\n\
             Instale no PATH ou rode scripts/setup-tools.ps1 (Windows) / scripts/setup-tools.sh (Linux)\n\
             ou defina BENE_TOOLS_DIR / BENE_YTDLP.\n\
             O player (ffplay) é no computador que roda o CLI, não na VM.",
            ytdlp.display()
        ));
    }
    let ffmpeg = ffmpeg();
    if !executable_available(&ffmpeg) {
        return Err(format!(
            "ffmpeg ausente no servidor (tentado: {}; necessário para resume com posição).\n\
             Instale ffmpeg no PATH ou via setup-tools.",
            ffmpeg.display()
        ));
    }
    Ok(())
}

/// Cliente remoto que escuta o stream precisa de ffplay (ou `--local-playback`).
pub fn require_client_player() -> Result<(), String> {
    let ffplay = ffplay();
    if executable_available(&ffplay) {
        return Ok(());
    }
    Err(format!(
        "ffplay ausente neste PC (tentado: {}).\n\
         Rode setup-tools no cliente, instale ffmpeg, ou use --local-playback.",
        ffplay.display()
    ))
}