use anyhow::Context;
use bene_core::tools;
use std::io::Write;
use std::process::{Command, Stdio};
use tokio::io::AsyncReadExt;
use tokio::process::Command as TokioCommand;
use tokio::sync::broadcast;
use tokio::task::JoinHandle;

/// Lê áudio (yt-dlp ± ffmpeg) e republica para assinantes HTTP/ffplay.
pub struct AudioPump {
    tx: broadcast::Sender<Vec<u8>>,
    join: JoinHandle<()>,
}

impl AudioPump {
    /// `start_offset_secs`: posição na faixa (ex.: após `resume` do host).
    pub fn spawn(webpage_url: &str, start_offset_secs: u32) -> anyhow::Result<Self> {
        let url = webpage_url.to_string();
        let (tx, _) = broadcast::channel::<Vec<u8>>(48);
        let tx_worker = tx.clone();
        let join = tokio::spawn(async move {
            if let Err(e) = pump_audio(&url, start_offset_secs, tx_worker).await {
                tracing::warn!(error = %e, "stream.pump.end");
            }
        });
        Ok(Self { tx, join })
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Vec<u8>> {
        self.tx.subscribe()
    }
}

impl Drop for AudioPump {
    fn drop(&mut self) {
        self.join.abort();
    }
}

async fn pump_audio(
    webpage_url: &str,
    start_offset_secs: u32,
    tx: broadcast::Sender<Vec<u8>>,
) -> anyhow::Result<()> {
    if start_offset_secs == 0 {
        return pump_ytdlp_stdout(webpage_url, tx).await;
    }
    let direct = tokio::task::spawn_blocking({
        let url = webpage_url.to_string();
        move || resolve_direct_stream_url(&url)
    })
    .await
    .context("resolve join")??;
    pump_ffmpeg_from_offset(&direct, start_offset_secs, tx).await
}

async fn pump_ytdlp_stdout(url: &str, tx: broadcast::Sender<Vec<u8>>) -> anyhow::Result<()> {
    let mut child = TokioCommand::new(tools::ytdlp())
        .args([
            "-f",
            "bestaudio",
            "--no-playlist",
            "--no-warnings",
            "-o",
            "-",
            url,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context("yt-dlp spawn (instale no PATH)")?;
    let mut stdout = child.stdout.take().context("yt-dlp stdout")?;
    let mut buf = [0u8; 16_384];
    loop {
        let n = stdout.read(&mut buf).await.context("read yt-dlp")?;
        if n == 0 {
            break;
        }
        if tx.send(buf[..n].to_vec()).is_err() {
            break;
        }
    }
    let _ = child.kill().await;
    Ok(())
}

fn resolve_direct_stream_url(webpage_url: &str) -> anyhow::Result<String> {
    let out = Command::new(tools::ytdlp())
        .args([
            "-f",
            "bestaudio/best",
            "--no-playlist",
            "--no-warnings",
            "-g",
            webpage_url,
        ])
        .stderr(Stdio::null())
        .output()
        .context("yt-dlp -g")?;
    if !out.status.success() {
        anyhow::bail!("yt-dlp -g falhou");
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text
        .lines()
        .find(|l| !l.trim().is_empty())
        .context("URL vazia")?;
    Ok(line.trim().to_string())
}

async fn pump_ffmpeg_from_offset(
    stream_url: &str,
    start_offset_secs: u32,
    tx: broadcast::Sender<Vec<u8>>,
) -> anyhow::Result<()> {
    let offset = start_offset_secs.to_string();
    let mut child = TokioCommand::new(tools::ffmpeg())
        .args([
            "-nostdin",
            "-loglevel",
            "error",
            "-ss",
            &offset,
            "-i",
            stream_url,
            "-f",
            "mp3",
            "-vn",
            "-acodec",
            "libmp3lame",
            "-q:a",
            "5",
            "pipe:1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context("ffmpeg seek spawn")?;
    let mut stdout = child.stdout.take().context("ffmpeg stdout")?;
    let mut buf = [0u8; 16_384];
    loop {
        let n = stdout.read(&mut buf).await.context("read ffmpeg")?;
        if n == 0 {
            break;
        }
        if tx.send(buf[..n].to_vec()).is_err() {
            break;
        }
    }
    let _ = child.kill().await;
    Ok(())
}

/// Toca bytes do broadcast no alto-falante da máquina (ffplay).
pub fn play_pipe(mut rx: broadcast::Receiver<Vec<u8>>) -> anyhow::Result<()> {
    let mut child = Command::new(tools::ffplay())
        .args(["-nodisp", "-autoexit", "-loglevel", "quiet", "-"])
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context("ffplay (instale ffmpeg)")?;
    let stdin = child.stdin.as_mut().context("ffplay stdin")?;
    while let Ok(chunk) = rx.blocking_recv() {
        stdin.write_all(&chunk).context("write ffplay")?;
    }
    let status = child.wait().context("ffplay wait")?;
    if !status.success() && status.code() != Some(1) {
        anyhow::bail!("ffplay saiu com código {:?}", status.code());
    }
    Ok(())
}