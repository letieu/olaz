//! Zalo client in Rust — complete TUI & GUI.
//!
//! Protocol reimplemented from Zalo PC 26.10.11.

#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use anyhow::Result;
use session::Session;
pub use olaz::{
    account_manager, audio, chat, clock, crypto, data_dir, endpoints,
    gui, history_sync, logger, login, media_resources, message_model,
    param_cipher, qr, reactions, session, single_instance, socket, storage_manager,
    store, unread,
};

pub const POLL_SECS: u64 = 4;


/// Drop AppKit's "getApplicationProperty: called with invalid property" spam (emitted by
/// NSTextInputContext while a native IMK input method such as Vietnamese Simple Telex is active)
/// from stderr while forwarding every other line unchanged.
#[cfg(target_os = "macos")]
fn quiet_appkit_input_noise() {
    use std::ffi::c_int;
    extern "C" {
        fn pipe(fds: *mut c_int) -> c_int;
        fn dup(fd: c_int) -> c_int;
        fn dup2(old: c_int, new: c_int) -> c_int;
        fn close(fd: c_int) -> c_int;
        fn read(fd: c_int, buf: *mut u8, count: usize) -> isize;
        fn write(fd: c_int, buf: *const u8, count: usize) -> isize;
    }
    const NOISE: &str = "getApplicationProperty: called with invalid property";
    fn write_all(fd: c_int, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            let n = unsafe { write(fd, bytes.as_ptr(), bytes.len()) };
            if n <= 0 {
                return;
            }
            bytes = &bytes[n as usize..];
        }
    }
    // SAFETY: plain POSIX pipe/dup/read/write on fds owned by this process.
    unsafe {
        let mut fds = [0 as c_int; 2];
        if pipe(fds.as_mut_ptr()) != 0 {
            return;
        }
        let saved = dup(2);
        if saved < 0 {
            close(fds[0]);
            close(fds[1]);
            return;
        }
        if dup2(fds[1], 2) < 0 {
            close(fds[0]);
            close(fds[1]);
            close(saved);
            return;
        }
        close(fds[1]);
        let read_fd = fds[0];
        std::thread::spawn(move || {
            let mut pending: Vec<u8> = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                let n = unsafe { read(read_fd, buf.as_mut_ptr(), buf.len()) };
                if n <= 0 {
                    break;
                }
                pending.extend_from_slice(&buf[..n as usize]);
                while let Some(pos) = pending.iter().position(|&b| b == b'\n') {
                    let line: Vec<u8> = pending.drain(..=pos).collect();
                    if !String::from_utf8_lossy(&line).contains(NOISE) {
                        write_all(saved, &line);
                    }
                }
            }
            if !pending.is_empty() && !String::from_utf8_lossy(&pending).contains(NOISE) {
                write_all(saved, &pending);
            }
        });
    }
}

fn main() -> Result<()> {
    #[cfg(target_os = "macos")]
    quiet_appkit_input_noise();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("olaz v{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    #[cfg(windows)]
    if data_dir::set_persistent_directory(&args)? {
        return Ok(());
    }
    let launch_dir = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let data_path = data_dir::initialize(&args)?;
    if args.iter().any(|a| a == "--print-data-dir") {
        println!("{}", data_path.display());
        return Ok(());
    }
    if let Some(flag_index) = args
        .iter()
        .position(|a| a == "--export-cookie" || a.starts_with("--export-cookie="))
    {
        let out = match args[flag_index].strip_prefix("--export-cookie=") {
            Some(v) => std::path::PathBuf::from(v),
            None => match args.get(flag_index + 1).filter(|v| !v.starts_with('-')) {
                Some(v) => std::path::PathBuf::from(v),
                None => launch_dir.join("cookie.json"),
            },
        };
        let out = if out.is_absolute() { out } else { launch_dir.join(out) };
        session::export_zca_cookie(std::path::Path::new("session.json"), &out)?;
        println!("Đã xuất cookie cho zca-js: {}", out.display());
        return Ok(());
    }
    std::panic::set_hook(Box::new(|info| {
        use std::io::Write;
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let bt = std::backtrace::Backtrace::force_capture();
        let msg = format!("[{ts}] PANIC: {info}\n{bt}\n");
        eprint!("{msg}");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("crash.log")
        {
            let _ = f.write_all(msg.as_bytes());
        }
    }));
    let dev_mode = args
        .iter()
        .any(|a| a == "--dev" || a == "-v" || a == "--verbose");
    let dump = args.iter().any(|a| a == "-d" || a == "--dump");
    let dump_raw = args.iter().any(|a| a == "--dump-raw");
    let force_gui = args.iter().any(|a| a == "--gui");
    let force_logout = args.iter().any(|a| a == "--logout");
    // --auth status|set <key>|clear : manage the LLM API key (own auth, never opencode's).
    let cli_proxy: Option<String> = args
        .iter()
        .position(|a| a == "--proxy")
        .and_then(|i| args.get(i + 1).cloned())
        .or_else(|| {
            args.iter()
                .find_map(|a| a.strip_prefix("--proxy=").map(str::to_string))
        });

    // Only flips a flag; set early so single-instance errors below are logged in dev mode.
    logger::init(dev_mode);

    // Held until exit; the kernel releases the lock when this process ends.
    // `--logout` also probes the lock so it never deletes the session of a
    // GUI that is already running on the same data folder.
    let mut instance_guard = None;
    {
        let here = std::path::Path::new(".");
        match single_instance::acquire(here) {
            Ok(single_instance::Acquired::Primary(guard)) => {
                instance_guard = Some(guard);
            }
            Ok(single_instance::Acquired::AlreadyRunning) => {
                match single_instance::notify_running(here) {
                    Ok(()) => println!("ℹ️ olaz đang chạy, đã mở lại cửa sổ hiện có."),
                    Err(err) => eprintln!("olaz: không gọi được cửa sổ đang chạy: {err}"),
                }
                return Ok(());
            }
            // Fail open: a broken lock file must not keep the app from starting.
            Err(err) => logger::log_error("main::single_instance", &err.to_string()),
        }
    }

    if force_logout {
        let _ = std::fs::remove_file("session.json");
        let _ = std::fs::remove_file("threads_cache.json");
        println!("✓ Đã đăng xuất và xóa phiên lưu trữ cũ (session.json, threads_cache.json).");
        if !force_gui {
            return Ok(());
        }
    }

    macro_rules! user_msg {
        ($($arg:tt)*) => {
            println!($($arg)*);
        };
    }

    if dev_mode {
        user_msg!(
            "🔧 [DEV MODE ACTIVATED] – Quét log, chẩn đoán giao thức và trace chi tiết được bật."
        );
    } else {
        user_msg!("🔒 [PRODUCTION MODE] – Toàn bộ nhật ký và dev inspector được ẩn.");
    }

    let mut s = Session::new(dev_mode, dump, dump_raw)?;
    if let Some(ref p) = cli_proxy {
        if let Some(norm) = s.set_proxy(Some(p))? {
            user_msg!(
                "🌐 Đã kích hoạt Proxy cho phiên này: {}",
                session::redact_proxy_url(&norm)
            );
        }
    }

    let _session_restored = if !force_logout {
        match s.load_from_file("session.json") {
            Ok(_) if s.login.is_some() => {
            if let Some(li) = &s.login {
                let name = if li.display_name.is_empty() {
                    "Zalo User"
                } else {
                    &li.display_name
                };
                user_msg!(
                    "✓ Đã khôi phục phiên từ session.json: {name} (UIN: {})",
                    li.uin
                );
                true
            } else {
                false
            }
            }
            Ok(_) => false,
            Err(e) => {
                if std::path::Path::new("session.json").exists() {
                    eprintln!("⚠️ Không mở được session.json đã lưu: {e:#} (sẽ yêu cầu đăng nhập lại)");
                }
                false
            }
        }
    } else {
        false
    };



        println!("🚀 Đang khởi chạy giao diện đồ họa olaz (GPUI)…");
        let startup_uin = s.login.as_ref().map(|l| l.uin.as_str()).unwrap_or("");
        account_manager::set_active_uin(startup_uin);
        if !startup_uin.is_empty() {
            let _ = account_manager::save_current_account_snapshot(startup_uin);
        }
        gui::gpui_ui::run(s, dev_mode, instance_guard.as_mut())?;
        return Ok(());


}
