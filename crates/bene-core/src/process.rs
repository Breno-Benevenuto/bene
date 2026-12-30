//! Spawn de subprocessos sem janela de console no Windows.

use std::process::Command;

/// `CREATE_NO_WINDOW` — evita CMD/ffplay piscando no Windows.
#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Aplica flags para não abrir console ao spawnar ferramentas (ffplay, yt-dlp, …).
pub fn hide_console(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hide_console_does_not_panic_on_current_platform() {
        let mut cmd = Command::new(if cfg!(windows) { "cmd" } else { "true" });
        hide_console(&mut cmd);
    }
}