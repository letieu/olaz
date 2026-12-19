//! Locating and running the external `ffmpeg` binary (video thumbnails / transcode).

use std::sync::Mutex;

static VERIFIED_FFMPEG_EXE: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

#[cfg(target_os = "windows")]
const FFMPEG_BIN_NAME: &str = "ffmpeg.exe";
#[cfg(not(target_os = "windows"))]
const FFMPEG_BIN_NAME: &str = "ffmpeg";

fn is_usable_ffmpeg_file(path: &std::path::Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if (meta.permissions().mode() & 0o111) == 0 {
            return false;
        }
    }
    true
}


fn resolve_ffmpeg_exe_with(
    env_overrides: &[Option<std::ffi::OsString>],
    exe_dir: Option<&std::path::Path>,
    path_env: Option<&std::ffi::OsStr>,
    win_userprofile: Option<&std::path::Path>,
    win_localappdata: Option<&std::path::Path>,
    win_programdata: Option<&std::path::Path>,
    win_programfiles: Option<&std::path::Path>,
    win_programfiles_x86: Option<&std::path::Path>,
    include_system_fallbacks: bool,
) -> Option<std::path::PathBuf> {
    for raw_opt in env_overrides {
        if let Some(raw) = raw_opt {
            let trimmed = raw.to_string_lossy().trim().trim_matches('"').to_string();
            if !trimmed.is_empty() {
                let p = std::path::PathBuf::from(trimmed);
                if is_usable_ffmpeg_file(&p) {
                    return Some(p);
                }
            }
        }
    }

    if let Some(dir) = exe_dir {
        for cand in [dir.join(FFMPEG_BIN_NAME), dir.join("bin").join(FFMPEG_BIN_NAME)] {
            if is_usable_ffmpeg_file(&cand) {
                return Some(cand);
            }
        }
    }

    if let Some(pv) = path_env {
        for dir in std::env::split_paths(pv) {
            if dir.as_os_str().is_empty() {
                continue;
            }
            let cand = dir.join(FFMPEG_BIN_NAME);
            if is_usable_ffmpeg_file(&cand) {
                return Some(cand);
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Some(up) = win_userprofile {
            for cand in [
                up.join("scoop").join("apps").join("ffmpeg").join("current").join("bin").join("ffmpeg.exe"),
                up.join("scoop").join("shims").join("ffmpeg.exe"),
            ] {
                if is_usable_ffmpeg_file(&cand) {
                    return Some(cand);
                }
            }
        }
        if let Some(la) = win_localappdata {
            let link = la.join("Microsoft").join("WinGet").join("Links").join("ffmpeg.exe");
            if is_usable_ffmpeg_file(&link) {
                return Some(link);
            }
            if let Some(found) = scan_winget_gyan_ffmpeg(la) {
                return Some(found);
            }
        }
        if let Some(pd) = win_programdata {
            let choco = pd.join("chocolatey").join("bin").join("ffmpeg.exe");
            if is_usable_ffmpeg_file(&choco) {
                return Some(choco);
            }
        }
        if let Some(pf) = win_programfiles {
            let cand = pf.join("ffmpeg").join("bin").join("ffmpeg.exe");
            if is_usable_ffmpeg_file(&cand) {
                return Some(cand);
            }
        }
        if let Some(pf86) = win_programfiles_x86 {
            let cand = pf86.join("ffmpeg").join("bin").join("ffmpeg.exe");
            if is_usable_ffmpeg_file(&cand) {
                return Some(cand);
            }
        }
        if include_system_fallbacks {
            let root_cand = std::path::Path::new(r"C:\ffmpeg\bin\ffmpeg.exe");
            if is_usable_ffmpeg_file(root_cand) {
                return Some(root_cand.to_path_buf());
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (
            win_userprofile,
            win_localappdata,
            win_programdata,
            win_programfiles,
            win_programfiles_x86,
        );
        if include_system_fallbacks {
            for cand in [
                "/opt/homebrew/bin/ffmpeg",
                "/usr/local/bin/ffmpeg",
                "/usr/bin/ffmpeg",
            ] {
                let p = std::path::Path::new(cand);
                if is_usable_ffmpeg_file(p) {
                    return Some(p.to_path_buf());
                }
            }
        }
    }

    None
}

/// Resolve the `ffmpeg` executable path from env overrides, sibling binaries, `PATH`, and OS fallbacks.
pub fn resolve_ffmpeg_exe() -> Option<std::path::PathBuf> {
    let env_overrides = [
        std::env::var_os("FFMPEG_PATH"),
        std::env::var_os("OLAZ_FFMPEG"),
    ];
    let current_exe = std::env::current_exe().ok();
    let exe_dir = current_exe.as_deref().and_then(|p| p.parent());
    let path_env = std::env::var_os("PATH");
    let win_userprofile = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from);
    let win_localappdata = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from);
    let win_programdata = std::env::var_os("ProgramData").map(std::path::PathBuf::from);
    let win_programfiles = std::env::var_os("ProgramFiles").map(std::path::PathBuf::from);
    let win_programfiles_x86 = std::env::var_os("ProgramFiles(x86)").map(std::path::PathBuf::from);
    resolve_ffmpeg_exe_with(
        &env_overrides,
        exe_dir,
        path_env.as_deref(),
        win_userprofile.as_deref(),
        win_localappdata.as_deref(),
        win_programdata.as_deref(),
        win_programfiles.as_deref(),
        win_programfiles_x86.as_deref(),
        true,
    )
}

/// Build a `Command` targeting the resolved `ffmpeg` binary (suppressing console flash on Windows).
pub fn ffmpeg_command() -> std::process::Command {
    let cmd = match resolve_ffmpeg_exe() {
        Some(path) => std::process::Command::new(path),
        None => std::process::Command::new("ffmpeg"),
    };
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

/// Execute a subprocess with concurrent bounded `stdin` writer, bounded `stdout` reader, and hard timeout kill.
pub fn run_bounded_pipe_command(
    cmd: &mut std::process::Command,
    stdin_bytes: Option<&[u8]>,
    timeout: std::time::Duration,
    max_output_bytes: usize,
) -> Option<Vec<u8>> {
    use std::io::{Read, Write};
    cmd.stdin(if stdin_bytes.is_some() {
        std::process::Stdio::piped()
    } else {
        std::process::Stdio::null()
    })
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::null());
    let mut child = cmd.spawn().ok()?;
    let stdin_thread = stdin_bytes.and_then(|bytes| {
        child.stdin.take().map(|mut stdin| {
            let payload = bytes.to_vec();
            std::thread::spawn(move || {
                let _ = stdin.write_all(&payload);
                drop(stdin);
            })
        })
    });
    let stdout_thread = child.stdout.take().map(|stdout| {
        std::thread::spawn(move || {
            let cap = max_output_bytes.saturating_add(1) as u64;
            let mut buf = Vec::new();
            let _ = stdout.take(cap).read_to_end(&mut buf);
            buf
        })
    });
    let start = std::time::Instant::now();
    let mut killed = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    killed = true;
                    break None;
                }
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                killed = true;
                break None;
            }
        }
    };
    let output = stdout_thread
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    if let Some(h) = stdin_thread {
        let _ = h.join();
    }
    if killed || !status.is_some_and(|s| s.success()) {
        return None;
    }
    if output.is_empty() || output.len() > max_output_bytes {
        return None;
    }
    Some(output)
}

/// Check whether `ffmpeg` is available and passes `-version` (caches only verified path, never poisons missing).
pub fn is_ffmpeg_available() -> bool {
    let Some(exe) = resolve_ffmpeg_exe() else {
        return false;
    };
    if let Ok(g) = VERIFIED_FFMPEG_EXE.lock() {
        if g.as_ref() == Some(&exe) {
            return true;
        }
    }
    let mut cmd = std::process::Command::new(&exe);
    cmd.arg("-version")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let ok = cmd.status().map(|s| s.success()).unwrap_or(false);
    if ok {
        if let Ok(mut g) = VERIFIED_FFMPEG_EXE.lock() {
            *g = Some(exe);
        }
    }
    ok
}
