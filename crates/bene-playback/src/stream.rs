use anyhow::Context;
use std::process::Stdio;
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::sync::broadcast;
use tokio::task::JoinHandle;

/// Lê stdout do yt-dlp e republica para assinantes HTTP.
pub struct AudioPump {
    tx: broadcast::Sender<Vec<u8>>,
    join: JoinHandle<()>,
}

impl AudioPump {
    pub fn spawn(webpage_url: &str) -> anyhow::Result<Self> {
        let url = webpage_url.to_string();
        let (tx, _) = broadcast::channel::<Vec<u8>>(48);
        let tx_worker = tx.clone();
        let join = tokio::spawn(async move {
            if let Err(e) = pump_ytdlp(&url, tx_worker).await {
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

async fn pump_ytdlp(url: &str, tx: broadcast::Sender<Vec<u8>>) -> anyhow::Result<()> {
    let mut child = Command::new("yt-dlp")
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
    let mut stdout = child
        .stdout
        .take()
        .context("yt-dlp stdout")?;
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