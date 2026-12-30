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
         ou defina BENE_TOOLS_DIR apontando para a pasta com os binários.\n\
         Instalação Windows: use o instalador em installer/windows/ (pasta `.tools` ao lado do bened.exe).",
        missing.join("\n  - ")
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