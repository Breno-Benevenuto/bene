pub mod stream;

use anyhow::{Context, Result};
use bene_core::playback::Track;
use bene_core::process;
use bene_core::tools;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

/// Baixa áudio temporário e toca com o player padrão do SO (simples e confiável no Windows).
pub fn play_track(track: &Track, offset_secs: u64) -> Result<()> {
    let temp = std::env::temp_dir().join("bene");
    fs::create_dir_all(&temp)?;
    let pattern = temp.join(format!("{}.%(ext)s", track.video_id));
    if temp.join(format!("{}.mp3", track.video_id)).exists() {
        let path = temp.join(format!("{}.mp3", track.video_id));
        return play_file(&path, offset_secs);
    }

    let mut dl = Command::new(tools::ytdlp());
    process::hide_console(&mut dl);
    let status = dl
        .args([
            "-x",
            "--audio-format",
            "mp3",
            "--audio-quality",
            "5",
            "-o",
            pattern.to_str().context("path")?,
            "--no-playlist",
            "--no-warnings",
            &track.webpage_url,
        ])
        .status()
        .context("yt-dlp")?;
    if !status.success() {
        anyhow::bail!("yt-dlp não conseguiu baixar a faixa");
    }
    let path = temp.join(format!("{}.mp3", track.video_id));
    if !path.exists() {
        anyhow::bail!("arquivo de áudio não encontrado após download");
    }
    play_file(&path, offset_secs)
}

fn play_file(path: &PathBuf, offset_secs: u64) -> Result<()> {
    #[cfg(windows)]
    {
        let p = path.to_string_lossy().replace('\'', "''");
        if offset_secs > 0 {
            std::thread::sleep(Duration::from_secs(offset_secs.min(3600)));
        }
        let ps = format!(
            "$p = New-Object -ComObject WMPlayer.OCX; $p.URL = '{}'; $p.controls.play()",
            p
        );
        let mut wmp = Command::new("powershell");
        process::hide_console(&mut wmp);
        let status = wmp
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!("{ps}; while ($p.playState -eq 3) {{ Start-Sleep -Milliseconds 500 }}"),
            ])
            .status()
            .context("wmp")?;
        if status.success() {
            return Ok(());
        }
        let p = path.to_string_lossy();
        let mut open = Command::new("powershell");
        process::hide_console(&mut open);
        if open
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!("Start-Process -FilePath '{p}' -WindowStyle Hidden -Wait"),
            ])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            return Ok(());
        }
    }
    if offset_secs > 0 {
        std::thread::sleep(Duration::from_secs(offset_secs.min(3600)));
    }
    #[cfg(not(windows))]
    {
        let mut ff = Command::new(tools::ffplay());
        process::hide_console(&mut ff);
        if ff
            .args([
                "-nodisp",
                "-autoexit",
                "-loglevel",
                "quiet",
                path.to_str().unwrap_or(""),
            ])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            return Ok(());
        }
        opener::open(path).context("open audio")?;
        if let Some(track_len) = path.metadata().ok().map(|_| 180) {
            std::thread::sleep(Duration::from_secs(track_len));
        }
    }
    #[cfg(windows)]
    {
        let _ = path;
    }
    Ok(())
}