//! Spawn de subprocessos sem janela de console no Windows.

use std::process::Command;

/// `CREATE_NO_WINDOW` — subprocessos sem console visível (ffplay, yt-dlp, ffmpeg).
#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

/// Permite que o filho escape do job do pai (evita combinar com `DETACHED_PROCESS`).
#[cfg(windows)]
const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;

/// Flags para spawn de ferramentas (ffplay, yt-dlp, …) sem piscar CMD.
#[cfg(windows)]
pub fn tool_creation_flags() -> u32 {
    CREATE_NO_WINDOW
}

/// Flags para `bene listen-daemon` filho: sem console, novo grupo, sem `DETACHED_PROCESS`
/// (que conflita com `CREATE_NO_WINDOW` e pode abrir console vazio).
#[cfg(windows)]
pub fn background_child_creation_flags() -> u32 {
    CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB
}

#[cfg(not(windows))]
pub fn tool_creation_flags() -> u32 {
    0
}

#[cfg(not(windows))]
pub fn background_child_creation_flags() -> u32 {
    0
}

/// Aplica flags para não abrir console ao spawnar ferramentas (ffplay, yt-dlp, …).
pub fn hide_console(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(tool_creation_flags());
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

/// `listen-daemon` no Windows: solta o console herdado do terminal que rodou `bene play`.
pub fn free_console() {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Console::FreeConsole();
    }
    #[cfg(not(windows))]
    {
        // noop
    }
}

/// Spawn em segundo plano (`listen-daemon`): unix `setsid`; Windows sem `DETACHED_PROCESS`.
pub fn apply_background_child(cmd: &mut Command) {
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
        cmd.creation_flags(background_child_creation_flags());
    }
    #[cfg(not(any(unix, windows)))]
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

    #[test]
    fn background_flags_include_no_window_on_windows() {
        #[cfg(windows)]
        assert_ne!(background_child_creation_flags() & CREATE_NO_WINDOW, 0);
    }
}