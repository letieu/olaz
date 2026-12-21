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
extern "C" {
    fn pipe(fds: *mut std::ffi::c_int) -> std::ffi::c_int;
    fn dup(fd: std::ffi::c_int) -> std::ffi::c_int;
    fn dup2(old: std::ffi::c_int, new: std::ffi::c_int) -> std::ffi::c_int;
    fn close(fd: std::ffi::c_int) -> std::ffi::c_int;
    fn read(fd: std::ffi::c_int, buf: *mut u8, count: usize) -> isize;
    fn write(fd: std::ffi::c_int, buf: *const u8, count: usize) -> isize;
}

#[cfg(target_os = "macos")]
struct StderrQuietGuard {
    saved: std::ffi::c_int,
    handle: Option<std::thread::JoinHandle<()>>,
}

#[cfg(target_os = "macos")]
impl Drop for StderrQuietGuard {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            // Restore stderr and close the pipe writer so the reader drains and exits.
            unsafe {
                dup2(self.saved, 2);
            }
            let _ = handle.join();
            unsafe {
                close(self.saved);
            }
        }
    }
}

#[cfg(target_os = "macos")]
fn quiet_appkit_input_noise() -> Option<StderrQuietGuard> {
    use std::ffi::c_int;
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
            return None;
        }
        let saved = dup(2);
        if saved < 0 {
            close(fds[0]);
            close(fds[1]);
            return None;
        }
        if dup2(fds[1], 2) < 0 {
            close(fds[0]);
            close(fds[1]);
            close(saved);
            return None;
        }
        close(fds[1]);
        let read_fd = fds[0];
        let handle = std::thread::spawn(move || {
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
        Some(StderrQuietGuard {
            saved,
            handle: Some(handle),
        })
    }
}

/// Value of a `--flag value` or `--flag=value` CLI argument, if present.
fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let eq_prefix = format!("{flag}=");
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1).cloned())
        .filter(|v| !v.is_empty())
        .or_else(|| {
            args.iter()
                .find_map(|a| a.strip_prefix(&eq_prefix).map(str::to_string))
                .filter(|v| !v.is_empty())
        })
}

fn friendship_label(status: chat::FriendshipStatus) -> &'static str {
    use chat::FriendshipStatus::*;
    match status {
        Friend => "Bạn bè",
        OutgoingPending => "Đã gửi kết bạn",
        IncomingPending => "Có lời mời kết bạn",
        Stranger => "Người lạ",
        Unknown => "Chưa rõ",
    }
}

fn main() -> Result<()> {
    #[cfg(target_os = "macos")]
    let _stderr_guard = quiet_appkit_input_noise();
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
    // --search-phone <số> / --search-oa <oa_id>: one-shot lookup on the saved
    // session, printed to stdout, then exit (no GUI, no single-instance lock).
    // Friend requests (all one-shot, by user id):
    //   --friend-status <uid>            print the current friendship status
    //   --send-friend-request <uid> [--friend-msg <text>]
    //   --accept-friend-request <uid> | --reject-friend-request <uid>
    //   --undo-friend-request <uid>      (cancel a request I sent)
    let search_phone = flag_value(&args, "--search-phone");
    let search_oa = flag_value(&args, "--search-oa");
    let friend_status_uid = flag_value(&args, "--friend-status");
    let list_friend_requests = args.iter().any(|a| a == "--friend-requests");
    let friend_msg = flag_value(&args, "--friend-msg").unwrap_or_default();
    let friend_request: Option<(chat::FriendRequestAction, String)> =
        flag_value(&args, "--send-friend-request")
            .map(|uid| (chat::FriendRequestAction::Send, uid))
            .or_else(|| {
                flag_value(&args, "--accept-friend-request")
                    .map(|uid| (chat::FriendRequestAction::Accept, uid))
            })
            .or_else(|| {
                flag_value(&args, "--reject-friend-request")
                    .map(|uid| (chat::FriendRequestAction::Reject, uid))
            })
            .or_else(|| {
                flag_value(&args, "--undo-friend-request")
                    .map(|uid| (chat::FriendRequestAction::Undo, uid))
            });
    if search_phone.is_some()
        || search_oa.is_some()
        || friend_status_uid.is_some()
        || list_friend_requests
        || friend_request.is_some()
    {
        if !std::path::Path::new("session.json").exists() {
            anyhow::bail!("Chưa đăng nhập — hãy mở olaz và đăng nhập trước khi dùng lệnh này");
        }
        let mut search_session = Session::new(false, false, false)?;
        search_session.load_from_file("session.json")?;
        if search_session.login.is_none() {
            anyhow::bail!("Chưa đăng nhập — hãy mở olaz và đăng nhập trước khi dùng lệnh này");
        }
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        runtime.block_on(async move {
            if let Some(phone) = &search_phone {
                let r = chat::find_user_by_phone(&search_session, phone).await?;
                println!("Số điện thoại: {}", r.phone);
                println!("ID người dùng: {}", r.user_id);
                println!("Tên hiển thị: {}", r.display_name);
                println!("Tên Zalo: {}", r.zalo_name);
                if !r.status.is_empty() {
                    println!("Trạng thái: {}", r.status);
                }
                println!("Quan hệ: {}", friendship_label(r.friendship));
                if !r.avatar.is_empty() {
                    println!("Ảnh đại diện: {}", r.avatar);
                }
            }
            if let Some(oa_id) = &search_oa {
                let r = chat::find_oa_by_id(&search_session, oa_id).await?;
                println!("OA id: {}", r.oa_id);
                println!("Tên hiển thị: {}", r.display_name);
                println!("Tên Zalo: {}", r.zalo_name);
                match r.is_oa {
                    Some(true) => println!("Loại: Official Account (OA)"),
                    Some(false) => println!("Loại: Tài khoản người dùng thường"),
                    None => println!("Loại: Chưa rõ"),
                }
                if !r.status.is_empty() {
                    println!("Trạng thái: {}", r.status);
                }
                if !r.avatar.is_empty() {
                    println!("Ảnh đại diện: {}", r.avatar);
                }
            }
            if list_friend_requests {
                for incoming in [true, false] {
                    let label = if incoming {
                        "Lời mời kết bạn đến"
                    } else {
                        "Lời mời đã gửi"
                    };
                    match chat::get_friend_request_list(&search_session, incoming).await {
                        Ok(entries) => {
                            println!("{label}: {} mục", entries.len());
                            for e in &entries {
                                println!(
                                    "  {} · ID {} · {}",
                                    e.display_name, e.user_id, e.message
                                );
                            }
                        }
                        Err(err) => println!("{label}: không lấy được ({err})"),
                    }
                }
            }
            if let Some(uid) = &friend_status_uid {
                let st = chat::check_friendship_status(&search_session, uid).await?;
                println!("ID người dùng: {uid}");
                println!("Quan hệ: {}", friendship_label(st));
            }
            if let Some((action, uid)) = &friend_request {
                use chat::FriendRequestAction::*;
                let before = chat::check_friendship_status(&search_session, uid).await?;
                if !action.allows(before) {
                    anyhow::bail!(
                        "Không thể thực hiện thao tác này: quan hệ hiện tại là {}",
                        friendship_label(before)
                    );
                }
                match action {
                    Send => {
                        chat::send_friend_request(&search_session, uid, &friend_msg).await?;
                        println!("Đã gửi lời mời kết bạn tới {uid}");
                    }
                    Accept => {
                        chat::accept_friend_request(&search_session, uid).await?;
                        println!("Đã chấp nhận lời mời kết bạn từ {uid}");
                    }
                    Reject => {
                        chat::reject_friend_request(&search_session, uid).await?;
                        println!("Đã từ chối lời mời kết bạn từ {uid}");
                    }
                    Undo => {
                        chat::undo_friend_request(&search_session, uid).await?;
                        println!("Đã hủy lời mời kết bạn đã gửi tới {uid}");
                    }
                }
                let after = chat::check_friendship_status(&search_session, uid)
                    .await
                    .unwrap_or(chat::FriendshipStatus::Unknown);
                println!("Quan hệ hiện tại: {}", friendship_label(after));
            }
            Ok::<(), anyhow::Error>(())
        })?;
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
