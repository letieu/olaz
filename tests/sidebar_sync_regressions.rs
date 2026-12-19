use serde_json::json;
use std::collections::{HashMap, HashSet};
use olaz::chat::{
    apply_pinned_threads, is_in_stranger_box, is_stranger_thread, merge_previews,
    parse_pinned_conversations, parse_pinned_conversations_checked,
    prune_invalid_placeholder_threads, resolve_thread_preview_source, sanitize_pinned_thread_ids,
    summarize_stranger_box, ChatMessage, Thread,
};
use olaz::gui::sanitize_sidebar_preview_text;
use olaz::store::{MessageStore, StoredMessage, StoredThread};

fn make_thread(id: &str, name: &str, is_group: bool) -> Thread {
    Thread {
        id: id.to_string(),
        name: name.to_string(),
        is_group,
        ..Default::default()
    }
}

fn make_msg(id: &str, text: &str, ts: i64, is_outgoing: bool) -> ChatMessage {
    ChatMessage {
        id: id.to_string(),
        text: text.to_string(),
        ts,
        is_outgoing,
        ..Default::default()
    }
}

#[test]
fn parse_pinned_conversations_ignores_version_m1_and_handles_212() {
    let empty_with_version = json!({
        "error_code": 0,
        "data": {
            "conversations": [],
            "version": 1797044041611i64
        }
    });
    assert!(parse_pinned_conversations(&empty_with_version).is_empty());
    assert_eq!(
        parse_pinned_conversations_checked(&empty_with_version),
        Some(Vec::new())
    );

    let err_212 = json!({
        "error_code": 212,
        "error_message": "empty"
    });
    assert!(parse_pinned_conversations(&err_212).is_empty());
    assert_eq!(parse_pinned_conversations_checked(&err_212), Some(Vec::new()));

    let err_500 = json!({
        "error_code": 500,
        "error_message": "server error"
    });
    assert_eq!(parse_pinned_conversations_checked(&err_500), None);

    let mixed = json!({
        "error_code": 0,
        "data": {
            "conversations": ["m1", "u123456789012345678", "1797044041611", "g987654321098765432"],
            "version": 1797044041612i64
        }
    });
    assert_eq!(
        parse_pinned_conversations(&mixed),
        vec![
            "u123456789012345678".to_string(),
            "g987654321098765432".to_string()
        ]
    );
}

#[test]
fn sanitize_and_reconcile_pinned_threads_clears_stale_and_cloud_pins() {
    let polluted = vec![
        "1796918793310".to_string(),
        "1797044041611".to_string(),
        "m1".to_string(),
        "u123456789012345678".to_string(),
        "g987654321098765432".to_string(),
    ];
    let sanitized = sanitize_pinned_thread_ids(&polluted);
    assert_eq!(
        sanitized,
        vec![
            "123456789012345678".to_string(),
            "g987654321098765432".to_string()
        ]
    );

    let mut cloud = make_thread("2379961596042963975", "Cloud của tôi (Lưu trữ)", false);
    cloud.presentation.pinned = true;
    let mut friend = make_thread("123456789012345678", "Đỗ Thành", false);
    friend.presentation.pinned = false;
    let mut group = make_thread("987654321098765432", "Đtc", true);
    group.presentation.pinned = false;
    let mut stale = make_thread("555555555555555555", "Cũ", false);
    stale.presentation.pinned = true;

    let mut threads = vec![cloud, friend, group, stale];
    apply_pinned_threads(&mut threads, &sanitized);

    assert!(!threads[0].presentation.pinned);
    assert!(threads[1].presentation.pinned);
    assert!(threads[2].presentation.pinned);
    assert!(!threads[3].presentation.pinned);
}

#[test]
fn clear_unreads_skips_base32_ids_and_prune_keeps_valid_threads() {
    let mut threads = vec![make_thread("4432766235883631492", "Phong Pham", false)];
    let payload = json!({
        "error_code": 0,
        "data": {
            "clearUnreads": [
                { "idTo": "SI3CK9AF63A7AJAI2BO5GLABA8IAQQ80" },
                { "idTo": "4432766235883631492" },
                { "idTo": "9988776655443322110" }
            ]
        }
    });
    merge_previews(&mut threads, &payload);
    assert!(!threads
        .iter()
        .any(|t| t.id == "SI3CK9AF63A7AJAI2BO5GLABA8IAQQ80"));
    assert!(threads.iter().any(|t| t.id == "4432766235883631492"));
    assert!(threads.iter().any(|t| t.id == "9988776655443322110"));

    let empty_base32 = make_thread("SI3CK9AF63A7AJAI2BO5GLABA8IAQQ80", "Người dùng SI3CK9AF", false);
    let mut with_msg_base32 =
        make_thread("TI3CK9AF63A7AJAI2BO5GLABA8IAQQ81", "Có tin nhắn", false);
    with_msg_base32.messages.push(make_msg("m1", "Hi", 1000, false));
    let mut to_prune = vec![
        make_thread("4432766235883631492", "Phong Pham", false),
        empty_base32,
        with_msg_base32,
    ];
    prune_invalid_placeholder_threads(&mut to_prune);
    assert!(to_prune.iter().any(|t| t.id == "4432766235883631492"));
    assert!(!to_prune
        .iter()
        .any(|t| t.id == "SI3CK9AF63A7AJAI2BO5GLABA8IAQQ80"));
    assert!(to_prune
        .iter()
        .any(|t| t.id == "TI3CK9AF63A7AJAI2BO5GLABA8IAQQ81"));
}

#[test]
fn stranger_classification_and_box_summary_match_zalo_rules() {
    let mut friend_ids = HashSet::new();
    friend_ids.insert("1001".to_string());
    let send2me_id = "2379961596042963975";
    let own_uin = "769390114667130285";

    let mut friend_t = make_thread("1001", "Nguyễn Thị Dung", false);
    friend_t.messages.push(make_msg("m1", "Xin chào", 100, false));
    let mut group_t = make_thread("2001", "Đtc", true);
    group_t.messages.push(make_msg("m2", "Hi team", 200, false));
    let mut cloud_t = make_thread(send2me_id, "Cloud của tôi (Lưu trữ)", false);
    cloud_t.messages.push(make_msg("m3", "Note", 300, true));
    let mut self_t = make_thread(own_uin, "Đỗ Thành", false);
    self_t.messages.push(make_msg("m4", "Self", 400, true));
    let mut oa_t = make_thread("3001", "Trợ lý Kiki", false);
    oa_t.presentation.is_oa = Some(true);
    oa_t.messages.push(make_msg("m5", "News", 500, false));
    let mut zcloud_t = make_thread("3002", "zCloud", false);
    zcloud_t.messages.push(make_msg("m6", "Promo", 600, false));

    let mut phong_pham = make_thread("4432766235883631492", "Phong Pham", false);
    phong_pham.preview = "Cho em xem điện thoại".to_string();
    phong_pham.messages.push(ChatMessage {
        id: "m7".to_string(),
        text: "Cho em xem điện thoại".to_string(),
        ts: 1796700000000,
        time: "4 ngày".to_string(),
        is_outgoing: false,
        ..Default::default()
    });

    let mut replied_stranger = make_thread("4002", "Hoang", false);
    replied_stranger.preview = "Ok bạn".to_string();
    replied_stranger.messages.push(make_msg("m8", "Ok bạn", 1796800000000, true));

    let mut hidden_stranger = make_thread("4003", "Ẩn", false);
    hidden_stranger.preview = "Secret".to_string();
    hidden_stranger.presentation.hidden = true;
    hidden_stranger.messages.push(make_msg("m9", "Secret", 1796900000000, false));

    assert!(!is_stranger_thread(&friend_t, &friend_ids, send2me_id, own_uin));
    assert!(!is_stranger_thread(&group_t, &friend_ids, send2me_id, own_uin));
    assert!(!is_stranger_thread(&cloud_t, &friend_ids, send2me_id, own_uin));
    assert!(!is_stranger_thread(&self_t, &friend_ids, send2me_id, own_uin));
    assert!(!is_stranger_thread(&oa_t, &friend_ids, send2me_id, own_uin));
    assert!(!is_stranger_thread(&zcloud_t, &friend_ids, send2me_id, own_uin));

    assert!(is_stranger_thread(&phong_pham, &friend_ids, send2me_id, own_uin));
    assert!(is_in_stranger_box(&phong_pham, &friend_ids, send2me_id, own_uin, false));
    assert!(is_stranger_thread(&replied_stranger, &friend_ids, send2me_id, own_uin));
    assert!(!is_in_stranger_box(&replied_stranger, &friend_ids, send2me_id, own_uin, false));
    assert!(!is_in_stranger_box(&hidden_stranger, &friend_ids, send2me_id, own_uin, true));

    let threads = vec![
        friend_t,
        group_t,
        cloud_t,
        self_t,
        oa_t,
        zcloud_t,
        phong_pham,
        replied_stranger,
        hidden_stranger,
    ];
    let mut unread = HashMap::new();
    unread.insert("4432766235883631492".to_string(), 2);
    unread.insert("4003".to_string(), 5);

    let summary = summarize_stranger_box(
        &threads,
        &unread,
        &friend_ids,
        send2me_id,
        own_uin,
        |t| t.presentation.hidden,
    );
    assert_eq!(summary.count, 1);
    assert_eq!(summary.unread_total, 2);
    assert_eq!(summary.latest_ts, 1796700000000);
    assert_eq!(summary.latest_time, "4 ngày");
}

#[test]
fn preview_fixes_photo_on_zpcloud_link_title_and_literal_slash() {
    let mut threads = vec![make_thread("2379961596042963975", "Cloud của tôi", false)];
    let photo_payload = json!({
        "error_code": 0,
        "data": {
            "msgs": [{
                "msgId": "8589094125728",
                "uidFrom": "769390114667130285",
                "idTo": "2379961596042963975",
                "msgType": "chat.photo",
                "ts": 1797044041000i64,
                "content": {
                    "href": "https://f2005-zpcloud.zdn.vn/photo/3b22afaaf91f7941200e.jpg",
                    "thumb": "https://f2005-zpcloud.zdn.vn/thumb/3b22afaaf91f7941200e.jpg",
                    "title": "3b22afaaf91f7941200e.jpg",
                    "params": "{\"fileSize\":12345}"
                }
            }]
        }
    });
    merge_previews(&mut threads, &photo_payload);
    let parsed_msg = threads[0].messages.last().expect("photo msg parsed");
    assert_eq!(parsed_msg.link_src.as_deref(), Some("Hình ảnh Zalo"));
    assert_eq!(parsed_msg.text, "[Hình ảnh]");
    assert_eq!(threads[0].preview, "[Hình ảnh]");

    let link_msg = ChatMessage {
        text: "https://maps.app.goo.gl/U5pcTP6mdvZXjA2k9".to_string(),
        link_title: Some("Tôi đang trên đường tới. Bạn có thể xem tiến độ".to_string()),
        ..Default::default()
    };
    let resolved_link =
        resolve_thread_preview_source(&link_msg.text, Some(&link_msg));
    assert_eq!(
        resolved_link,
        "[Link] Tôi đang trên đường tới. Bạn có thể xem tiến độ"
    );
    assert_eq!(
        sanitize_sidebar_preview_text(&resolved_link),
        "Liên kết: Tôi đang trên đường tới. Bạn có thể xem tiến độ"
    );

    let legacy_photo_msg = ChatMessage {
        text: "[Tập tin] 3b22afaaf91f7941200e.jpg".to_string(),
        link_url: Some("https://f2005-zpcloud.zdn.vn/photo/3b22afaaf91f7941200e.jpg".to_string()),
        link_src: Some("Tập tin Zalo".to_string()),
        ..Default::default()
    };
    assert_eq!(
        resolve_thread_preview_source(&legacy_photo_msg.text, Some(&legacy_photo_msg)),
        "[Hình ảnh]"
    );

    assert_eq!(sanitize_sidebar_preview_text("/"), "/");
    assert_eq!(sanitize_sidebar_preview_text("/-"), "Biểu cảm");
}

#[test]
fn page_msgs_route_by_uid_from_and_mark_thread_as_oa() {
    let mut threads = Vec::new();
    let payload = json!({
        "error_code": 0,
        "data": {
            "pageMsgs": [{
                "msgId": "8590001112223",
                "uidFrom": "3912043142837777994",
                "idTo": "769390114667130285",
                "dName": "Thế Giới Kim Cương",
                "msgType": "chat.webcontent.v2",
                "ts": 1796863500000i64,
                "content": {
                    "title": "RƯỚC QUÀ NHƯ Ý - ĐÓN MÙA RỰC RỠ",
                    "description": "Ưu đãi mua sắm cuối năm",
                    "href": "https://example.invalid/oa/promo"
                }
            }]
        }
    });
    merge_previews(&mut threads, &payload);
    assert!(!threads.iter().any(|t| t.id == "769390114667130285"));
    let oa = threads
        .iter()
        .find(|t| t.id == "3912043142837777994")
        .expect("OA thread should be created under uidFrom");
    assert_eq!(oa.presentation.is_oa, Some(true));
    assert_eq!(oa.messages.len(), 1);
}

#[test]
fn sqlite_hydrate_prunes_empty_base32_threads_and_keeps_valid_or_nonempty() {
    let mut store = MessageStore::open(":memory:").expect("open in-memory store");
    for (tid, name) in [
        ("SI3CK9AF63A7AJAI2BO5GLABA8IAQQ80", "Người dùng SI3CK9AF"),
        ("TI3CK9AF63A7AJAI2BO5GLABA8IAQQ81", "Có tin nhắn"),
        ("4432766235883631492", "Phong Pham"),
    ] {
        store
            .upsert_thread(&StoredThread {
                thread_id: tid.to_string(),
                name: name.to_string(),
                is_group: false,
                last_ts: 100,
                vanish_duration_sec: 0,
                vanish_started_at_sec: 0,
                last_read_msg_id: String::new(),
            })
            .expect("upsert thread");
    }

    let msg = make_msg("m_base32_keep", "Giữ lại vì có tin", 1_796_700_000_000, false);
    let mut sm = StoredMessage::from(&msg);
    sm.thread_id = "TI3CK9AF63A7AJAI2BO5GLABA8IAQQ81".to_string();
    store.upsert_message(&sm).expect("upsert message");

    let mut threads = Vec::new();
    store
        .hydrate_threads(&mut threads, 20)
        .expect("hydrate threads");

    assert!(!threads
        .iter()
        .any(|t| t.id == "SI3CK9AF63A7AJAI2BO5GLABA8IAQQ80"));
    assert!(threads
        .iter()
        .any(|t| t.id == "TI3CK9AF63A7AJAI2BO5GLABA8IAQQ81"));
    assert!(threads.iter().any(|t| t.id == "4432766235883631492"));

    let remaining = store.all_threads().expect("query remaining threads");
    assert!(!remaining
        .iter()
        .any(|t| t.thread_id == "SI3CK9AF63A7AJAI2BO5GLABA8IAQQ80"));
    assert!(remaining
        .iter()
        .any(|t| t.thread_id == "TI3CK9AF63A7AJAI2BO5GLABA8IAQQ81"));
    assert!(remaining
        .iter()
        .any(|t| t.thread_id == "4432766235883631492"));
}
