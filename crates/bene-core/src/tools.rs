use crate::process;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn tools_dir_display() -> String {
    tools_dir().display().to_string()
}

/// Pasta de binários empacotados (ex.: `.tools/` na raiz do deploy ou ao lado do `.exe` instalado).
fn tools_dir() -> PathBuf {
    if let Ok(p) = std::env::var("BENE_TOOLS_DIR") {
        return PathBuf::from(p);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let beside = parent.join(".tools");
            if beside.is_dir() {
                return beside;
            }
        }
    }
    PathBuf::from(".tools")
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
    let probe = |args: &[&str]| {
        let mut cmd = Command::new(&*name);
        process::hide_console(&mut cmd);
        cmd.args(args)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    };
    probe(&["--version"]) || probe(&["-version"])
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
         Rode setup-tools no cliente, instale ffmpeg, ou use --local-playback.\n\
         Instalação Windows: instalador em installer/windows/ (pasta `.tools` ao lado do executável).",
        ffplay.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_dir_uses_bene_tools_dir_env() {
        let key = "BENE_TOOLS_DIR";
        let prev = std::env::var(key).ok();
        std::env::set_var(key, "/tmp/bene-tools-test");
        assert_eq!(tools_dir_display(), "/tmp/bene-tools-test");
        match prev {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
    }

    #[test]
    fn resolve_executable_prefers_env_override_when_file_exists() {
        let key = "BENE_YTDLP";
        let prev = std::env::var(key).ok();
        let dir = std::env::temp_dir().join("bene-tools-test");
        std::fs::create_dir_all(&dir).expect("temp dir");
        let fake = dir.join("ytdlp.exe");
        std::fs::write(&fake, b"").expect("temp file");
        std::env::set_var(key, &fake);
        let p = ytdlp();
        assert_eq!(p, fake);
        std::fs::remove_file(&fake).ok();
        match prev {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
    }
}