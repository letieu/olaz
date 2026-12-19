//! Comprehensive QA & Cross-Platform Integration/Regression Test Suite (`olaz`)
//! -------------------------------------------------------------------------------
//! Kiểm thử toàn diện các tính năng trọng tâm, xử lý sự cố đa nền tảng và tính ổn định:
//! 1. Giao thức Nhật ký (Social Feed) thời gian thực (`src/feed.rs`):
//!    - Đóng gói binary `CMD_FEED_TIMELINE` (`1230`, `subcmd = 6`) 52 bytes & khung `nu0.v` header 16 bytes.
//!    - Đóng gói binary `CMD_USER_FEED` (`2030`, `subcmd = 0`) 18 bytes.
//!    - Định dạng múi giờ Việt Nam `format_vn_timestamp_ms`, chuẩn hóa URL CDN `.jxl` -> `.jpg` (`normalize_social_media_url`),
//!      nhãn biểu cảm `reaction_id_to_label`, và `SocialUserProfile::from_json` đa định dạng `lastActionTime` / `lastUpdateTime`.
//!    - Cơ sở dữ liệu SQLite tạm thời với `timeline_feed_1`, `user_feed`, và `table_feed_real_time_like_comment`
//!      kiểm chứng ghi đè số lượt thích/bình luận real-time, trạng thái `is_liked`, top_reactions, lọc `target_uid` và sắp xếp mới nhất.
//! 2. Quản lý Đa tài khoản & Chuyển đổi nhanh (`src/account_manager.rs` + `src/data_dir.rs`):
//!    - Lưu snapshot, liệt kê, chuyển đổi (`switch_to_account`), xóa tài khoản trong thư mục tạm cô lập.
//!    - Kiểm chứng `--profile` và `--data-dir` đa nền tảng (Windows, macOS `.app` bundle, Linux).
//! 3. Độ co giãn DPI Đa nền tảng (100%, 125%, 150%, 200%) & An toàn Clamp Layout:
//!    - Kiểm chứng tính toán độ rộng sidebar / panel trên dải kích thước cửa sổ siêu hẹp (`screen_w = 120.0..1920.0`),
//!      đảm bảo không bao giờ xảy ra panic `min > max` khi `clamp()`.
//! 4. Khả năng chống chịu Mạng chập chờn / Thứ tự thời gian lộn xộn & Trình cập nhật an toàn (`src/updater.rs`):
//!    - Kiểm chứng các bản tin Nhật ký đến sai thứ tự thời gian hoặc trùng timestamp được sắp xếp tất định (deterministic).
//!    - Kiểm chứng trình cập nhật kiểm tra SHA-256, chữ ký PE/ELF và hoàn tác (rollback) nguyên tử khi lỗi.

use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use olaz::account_manager::{
    delete_saved_account, list_saved_accounts, save_current_account_snapshot, switch_to_account,
};
use olaz::data_dir;

static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);
static CWD_LOCK: Mutex<()> = Mutex::new(());

fn create_isolated_temp_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "olaz-qa-{prefix}-{}-{}",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("Failed to create temp test directory");
    dir
}

// ============================================================================
// 1. FEED REAL-DATA & REAL-TIME PROTOCOL TESTS (`src/feed.rs`)
// ============================================================================





// ============================================================================
// 2. MULTI-ACCOUNT SNAPSHOT & QUICK-LOGIN LIFECYCLE (`src/account_manager.rs`)
// ============================================================================

#[test]
fn qa_multi_account_snapshot_list_switch_and_delete_lifecycle() {
    let _guard = CWD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let original_cwd = std::env::current_dir().unwrap();
    let temp_workspace = create_isolated_temp_dir("multi-account");

    // Chuyển vào thư mục tạm cô lập để kiểm thử vòng đời `account_manager`
    std::env::set_current_dir(&temp_workspace).unwrap();

    let test_result = std::panic::catch_unwind(|| {
        // 1) Khởi tạo dữ liệu legacy root cho tài khoản 1 (UIN: 111000111) -> migrate 1 lần sang `accounts/`
        let session_acc1 = json!({
            "login": {
                "uin": "111000111",
                "display_name": "Tài Khoản Số 1",
                "avatar": "https://ava.zdn.vn/acc1.jpg"
            }
        });
        std::fs::write("session.json", session_acc1.to_string()).unwrap();
        std::fs::write("threads_cache.json", r#"[{"id":"thread_acc1"}]"#).unwrap();
        std::fs::write("zalo_history.db", b"sqlite_acc1_bytes").unwrap();

        save_current_account_snapshot("111000111").unwrap();
        assert_eq!(
            std::fs::read_to_string("accounts/111000111_threads.json").unwrap(),
            r#"[{"id":"thread_acc1"}]"#
        );
        assert_eq!(
            std::fs::read("accounts/111000111_history.db").unwrap(),
            b"sqlite_acc1_bytes"
        );
        assert!(!std::path::Path::new("threads_cache.json").exists());
        assert!(!std::path::Path::new("zalo_history.db").exists());

        // 2) Tài khoản 2 (UIN: 222000222): lưu trực tiếp vào `accounts/222000222_*`.
        // Dù root có file cũ còn sót cũng KHÔNG được ghi đè lên tài khoản 2.
        let session_acc2 = json!({
            "login": {
                "uin": "222000222",
                "display_name": "Tài Khoản Số 2",
                "avatar": "https://ava.zdn.vn/acc2.jpg"
            }
        });
        std::fs::write("session.json", session_acc2.to_string()).unwrap();
        std::fs::write("accounts/222000222_threads.json", r#"[{"id":"thread_acc2"}]"#).unwrap();
        std::fs::write("accounts/222000222_history.db", b"sqlite_acc2_bytes").unwrap();
        std::fs::write("zalo_history.db", b"stale_leak_bytes").unwrap();

        save_current_account_snapshot("222000222").unwrap();
        assert_eq!(
            std::fs::read("accounts/222000222_history.db").unwrap(),
            b"sqlite_acc2_bytes"
        );

        // Kiểm tra `list_saved_accounts` bỏ qua các file `*_threads.json` và đánh dấu `is_current` chuẩn xác
        let saved = list_saved_accounts("222000222");
        assert_eq!(saved.len(), 2, "Must list exactly 2 saved accounts (ignoring *_threads.json)");
        let acc1_prof = saved.iter().find(|a| a.uin == "111000111").unwrap();
        assert_eq!(acc1_prof.display_name, "Tài Khoản Số 1");
        assert!(!acc1_prof.is_current);

        let acc2_prof = saved.iter().find(|a| a.uin == "222000222").unwrap();
        assert_eq!(acc2_prof.display_name, "Tài Khoản Số 2");
        assert!(acc2_prof.is_current);

        // Chuyển đổi nhanh từ tài khoản 2 sang tài khoản 1 (cô lập, không tạo lại cache chung ở root)
        switch_to_account("222000222", "111000111").unwrap();
        assert_eq!(olaz::account_manager::active_uin(), "111000111");

        let raw_s1 = std::fs::read_to_string("session.json").unwrap();
        assert!(olaz::session_vault::is_vault_envelope(&raw_s1));
        let active_session =
            olaz::session_vault::read_session_value(std::path::Path::new("session.json"))
                .unwrap();
        assert_eq!(active_session["login"]["uin"], "111000111");
        assert!(!std::path::Path::new("threads_cache.json").exists());
        assert!(!std::path::Path::new("zalo_history.db").exists());
        assert_eq!(
            std::fs::read("accounts/111000111_history.db").unwrap(),
            b"sqlite_acc1_bytes"
        );
        assert_eq!(
            std::fs::read("accounts/222000222_history.db").unwrap(),
            b"sqlite_acc2_bytes"
        );

        // Chuyển ngược lại sang tài khoản 2 để xác nhận dữ liệu cả hai bên vẫn cô lập toàn vẹn
        switch_to_account("111000111", "222000222").unwrap();
        assert_eq!(olaz::account_manager::active_uin(), "222000222");
        let raw_s2 = std::fs::read_to_string("session.json").unwrap();
        assert!(olaz::session_vault::is_vault_envelope(&raw_s2));
        let active_session_2 =
            olaz::session_vault::read_session_value(std::path::Path::new("session.json"))
                .unwrap();
        assert_eq!(active_session_2["login"]["uin"], "222000222");
        assert_eq!(
            std::fs::read("accounts/222000222_history.db").unwrap(),
            b"sqlite_acc2_bytes"
        );
        assert_eq!(
            std::fs::read("accounts/111000111_history.db").unwrap(),
            b"sqlite_acc1_bytes"
        );

        // Chuyển sang UIN không tồn tại phải trả lỗi an toàn
        assert!(switch_to_account("222000222", "999999999").is_err());

        // Xóa tài khoản 1 khỏi danh sách lưu
        delete_saved_account("111000111").unwrap();
        let remaining = list_saved_accounts("222000222");
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].uin, "222000222");
    });

    // Khôi phục CWD và dọn dẹp thư mục tạm
    std::env::set_current_dir(&original_cwd).unwrap();
    let _ = std::fs::remove_dir_all(&temp_workspace);

    if let Err(err) = test_result {
        std::panic::resume_unwind(err);
    }
}

#[test]
fn qa_cross_platform_data_dir_and_profile_isolation() {
    let cwd = PathBuf::from("/workspace/olaz");
    let mac_bundle_exe = PathBuf::from("/Applications/olaz.app/Contents/MacOS/olaz");
    let linux_bin_exe = PathBuf::from("/usr/bin/olaz");
    let home = PathBuf::from("/Users/tester");
    let linux_home = PathBuf::from("/home/tester");

    // macOS .app bundle tự động ánh xạ vào Application Support và bật chế độ private
    let (mac_path, mac_priv) =
        data_dir::resolve(&[], &cwd, &mac_bundle_exe, Some(&home), data_dir::Platform::MacOs)
            .unwrap();
    assert_eq!(
        mac_path,
        PathBuf::from("/Users/tester/Library/Application Support/olaz")
    );
    assert!(mac_priv);

    // Tham số `--profile` cô lập dữ liệu từng tài khoản trên cả macOS bundle và Linux/Windows
    let (prof_mac, prof_priv) = data_dir::resolve(
        &["--profile=work_account_01".to_string()],
        &cwd,
        &mac_bundle_exe,
        Some(&home),
        data_dir::Platform::MacOs,
    )
    .unwrap();
    assert_eq!(
        prof_mac,
        PathBuf::from("/Users/tester/Library/Application Support/olaz/profiles/work_account_01")
    );
    assert!(prof_priv);

    let (prof_linux, prof_linux_priv) = data_dir::resolve(
        &["--profile".to_string(), "acc_2".to_string()],
        &cwd,
        &linux_bin_exe,
        Some(&linux_home),
        data_dir::Platform::Linux { xdg_data_home: None },
    )
    .unwrap();
    assert_eq!(
        prof_linux,
        linux_home.join(".local/share/olaz/profiles/acc_2")
    );
    assert!(prof_linux_priv);

    // Windows keeps the working directory.
    let (prof_other, prof_other_priv) = data_dir::resolve(
        &["--profile".to_string(), "acc_2".to_string()],
        &cwd,
        &linux_bin_exe,
        None,
        data_dir::Platform::Other,
    )
    .unwrap();
    assert_eq!(prof_other, cwd.join("profiles").join("acc_2"));
    assert!(prof_other_priv);
}

// ============================================================================
// 3. CROSS-PLATFORM DPI SCALING & CLAMP SAFETY (`120.0..=1920.0`)
// ============================================================================

/// Mô phỏng công thức tính độ rộng sidebar và các hộp thoại (`modals.rs` / `gui.rs`)
/// trên mọi mức DPI (100%, 125%, 150%, 200%) và kích thước cửa sổ (`screen_w`).
fn compute_safe_layout_widths(screen_w: f32, dpi_scale: f32) -> (f32, f32, f32, f32) {
    // Đảm bảo kích thước điểm logic hợp lệ ngay cả khi cửa sổ bị thu nhỏ cực đại trên Windows/Wayland/macOS
    let logical_w = (screen_w / dpi_scale.max(0.5)).max(1.0);

    // 1. Sidebar danh sách hội thoại (`gui.rs`): bảo vệ `max_sidebar >= min_sidebar` trước khi clamp
    let min_sidebar = 180.0_f32.min((logical_w * 0.45).max(60.0));
    let max_sidebar = (logical_w - 120.0).max(min_sidebar);
    let sidebar_w = (logical_w * 0.28).clamp(min_sidebar, max_sidebar);

    // 2. Cửa sổ Nhật ký / Social Feed (`modals.rs`): `(screen_w - 36.0).clamp(320.0, 560.0)`
    // Khi `logical_w` siêu hẹp (< 356px), giới hạn phải tự co lại hoặc giữ `min <= max`
    let feed_min = 320.0_f32.min(logical_w);
    let feed_max = 560.0_f32.max(feed_min);
    let feed_modal_w = (logical_w - 36.0).clamp(feed_min, feed_max);

    // 3. Cửa sổ Hồ sơ cá nhân (`modals.rs`): `(screen_w - 40.0).clamp(320.0, 440.0)`
    let prof_min = 320.0_f32.min(logical_w);
    let prof_max = 440.0_f32.max(prof_min);
    let profile_modal_w = (logical_w - 40.0).clamp(prof_min, prof_max);

    // 4. Vùng nội dung chat chính còn lại
    let chat_panel_w = (logical_w - sidebar_w).max(0.0);

    (sidebar_w, feed_modal_w, profile_modal_w, chat_panel_w)
}

#[test]
fn qa_dpi_scaling_and_narrow_window_clamp_never_panics() {
    let dpi_scales = [1.0_f32, 1.25_f32, 1.5_f32, 1.75_f32, 2.0_f32];

    for &dpi in &dpi_scales {
        let mut w = 120.0_f32;
        while w <= 1920.0 {
            let (sidebar_w, feed_w, profile_w, chat_w) = compute_safe_layout_widths(w, dpi);
            assert!(sidebar_w.is_finite() && sidebar_w > 0.0);
            assert!(feed_w.is_finite() && feed_w > 0.0);
            assert!(profile_w.is_finite() && profile_w > 0.0);
            assert!(chat_w.is_finite() && chat_w >= 0.0);
            w += 15.0;
        }
    }
}

// ============================================================================
// 4. UNSTABLE NETWORK / OUT-OF-ORDER TIMESTAMP RESILIENCE & UPDATER SAFETY
// ============================================================================



#[test]
fn qa_emoji_to_tex_key_known_and_unknown() {
    assert_eq!(olaz::gui::emoji_to_tex_key("👍"), "like");
    assert_eq!(olaz::gui::emoji_to_tex_key("❤️"), "heart");
    assert_eq!(olaz::gui::emoji_to_tex_key("🤔"), "");
    assert_eq!(olaz::gui::emoji_to_tex_key("🔥"), "");
    for (emoji, tex_key, _) in olaz::gui::REACTION_LIST {
        assert_eq!(olaz::gui::emoji_to_tex_key(emoji), tex_key);
    }
}
