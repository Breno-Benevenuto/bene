//! Processo em segundo plano que escuta o stream (ffplay) sem bloquear o terminal.

use anyhow::{Context, Result};
use bene_core::process;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const SUBCOMMAND: &str = "listen-daemon";

pub fn listen_pid_path() -> Result<PathBuf> {
    let base = dirs::config_dir().context("config dir")?;
    Ok(base.join("bene").join("listen.pid"))
}

pub fn read_listen_pid() -> Result<Option<u32>> {
    let path = listen_pid_path()?;
    read_pid_file(&path)
}

pub fn read_pid_file(path: &Path) -> Result<Option<u32>> {
    if !path.exists() {
        return Ok(None);
    }
    let s = fs::read_to_string(path)?.trim().to_string();
    if s.is_empty() {
        return Ok(None);
    }
    Ok(s.parse().ok())
}

pub fn write_listen_pid(pid: u32) -> Result<()> {
    let path = listen_pid_path()?;
  write_pid_file(&path, pid)
}

pub fn write_pid_file(path: &Path, pid: u32) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, pid.to_string())?;
    Ok(())
}

/// Encerra o daemon de escuta deste usuário (se existir).
pub fn stop_listen_daemon() -> Result<()> {
    if let Some(pid) = read_listen_pid()? {
        kill_process(pid);
        wait_process_exit(pid, 40);
    }
    clear_listen_pid_file()?;
    Ok(())
}

pub fn clear_listen_pid_file() -> Result<()> {
    let path = listen_pid_path()?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    Ok(())
}

/// Remove o arquivo de PID se ainda apontar para este processo (saída normal do daemon).
pub fn clear_listen_pid_if_current() -> Result<()> {
    let path = listen_pid_path()?;
    if read_pid_file(&path)? == Some(std::process::id()) {
        let _ = fs::remove_file(path);
    }
    Ok(())
}

pub fn process_running(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(unix)]
    {
        let mut cmd = Command::new("kill");
        process::hide_console(&mut cmd);
        cmd.args(["-0", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
    #[cfg(windows)]
    {
        let mut cmd = Command::new("tasklist");
        process::hide_console(&mut cmd);
        cmd.args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        match cmd.output() {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout);
                text.contains(&pid.to_string()) && !text.contains("No tasks")
            }
            Err(_) => false,
        }
    }
}

pub fn kill_process(pid: u32) {
    #[cfg(unix)]
    {
        let mut cmd = Command::new("kill");
        process::hide_console(&mut cmd);
        let _ = cmd
            .args(["-TERM", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(windows)]
    {
        let mut cmd = Command::new("taskkill");
        process::hide_console(&mut cmd);
        let _ = cmd
            .args(["/F", "/T", "/PID", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn wait_process_exit(pid: u32, attempts: u32) {
    for _ in 0..attempts {
        if !process_running(pid) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// `true` se o PID gravado em `listen.pid` ainda está em execução.
pub fn listen_daemon_running() -> Result<bool> {
    Ok(read_listen_pid()?
        .map(process_running)
        .unwrap_or(false))
}

/// Sobe `bene listen-daemon` destacado e grava o PID (encerra instância anterior).
pub fn spawn_listen_daemon(local_playback: bool, api: Option<&str>) -> Result<u32> {
    stop_listen_daemon()?;
    let exe = std::env::current_exe().context("current_exe")?;
    let mut cmd = Command::new(&exe);
    cmd.arg(SUBCOMMAND);
    if local_playback {
        cmd.arg("--local-playback");
    }
    if let Some(api) = api.filter(|s| !s.is_empty()) {
        cmd.arg("--api").arg(api);
    }
    apply_detached_flags(&mut cmd);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let child = cmd.spawn().with_context(|| format!("spawn {SUBCOMMAND}"))?;
    let pid = child.id();
    write_listen_pid(pid)?;
    Ok(pid)
}

fn apply_detached_flags(cmd: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(
            DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | process::CREATE_NO_WINDOW,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn current_process_is_running() {
        assert!(process_running(std::process::id()));
    }

    #[test]
    fn pid_roundtrip_tmpdir() {
        let dir = env::temp_dir().join(format!("bene-pid-test-{}", std::process::id()));
        let path = dir.join("listen.pid");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        write_pid_file(&path, 4242).unwrap();
        assert_eq!(read_pid_file(&path).unwrap(), Some(4242));
        let _ = fs::remove_dir_all(&dir);
    }
}