use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, RawInput};
use serde_json::json;
use zalo_rust::call::{conf_is_on_mic_wire_value, group_audio_state_wire_value};
use zalo_rust::chat::{
    build_native_voice_forward_params, build_seen_v2_request, extract_async_upload_controls,
    extract_status_seen_events, parse_voice_send_response, seen_receipt_target_for_thread,
    AsyncUploadDone, ChatMessage, NativeVoiceForward, Thread,
};
use zalo_rust::gui::{
    avatar_cache_key, format_windows_tray_notification, resolve_popup_avatar_url,
    voice_duration_secs, TrayBubbleMode,
};
use zalo_rust::message_model::{MessageKind, WireMessageRef};
use zalo_rust::store::{persist_threads, MessageStore};
use zalo_rust::unread::{extract_clear_unreads_with_default, ClearUnreadEvent};

#[test]
fn issue302_1on1_conf_is_on_mic_and_group_audio_state_polarity() {
    assert_eq!(conf_is_on_mic_wire_value(true), 0);
    assert_eq!(conf_is_on_mic_wire_value(false), 1);

    assert_eq!(group_audio_state_wire_value(true), 1);
    assert_eq!(group_audio_state_wire_value(false), 0);
}

#[test]
fn issue301_windows_tray_notification_respects_mode_and_mask() {
    assert_eq!(
        format_windows_tray_notification(
            TrayBubbleMode::Off,
            false,
            3,
            Some(("Nguyễn An", "Alo")),
            "Bạn có tin nhắn mới",
        ),
        None
    );

    assert_eq!(
        format_windows_tray_notification(
            TrayBubbleMode::Simple,
            false,
            3,
            Some(("Nguyễn An", "Alo")),
            "Bạn có tin nhắn mới",
        ),
        Some(("ctdozlite".to_string(), "Có 3 tin nhắn mới".to_string()))
    );

    assert_eq!(
        format_windows_tray_notification(
            TrayBubbleMode::Simple,
            true,
            3,
            Some(("Nguyễn An", "Alo")),
            "Bạn có tin nhắn mới",
        ),
        Some(("ctdozlite".to_string(), "Có 3 tin nhắn mới".to_string()))
    );

    assert_eq!(
        format_windows_tray_notification(
            TrayBubbleMode::Full,
            false,
            1,
            Some(("Nguyễn An", "Alo")),
            "Bạn có tin nhắn mới",
        ),
        Some(("Nguyễn An".to_string(), "Alo".to_string()))
    );

    assert_eq!(
        format_windows_tray_notification(
            TrayBubbleMode::Full,
            true,
            1,
            Some(("Nguyễn An", "Bí mật")),
            "Bạn có tin nhắn mới",
        ),
        Some(("ctdozlite".to_string(), "Bạn có thông báo mới".to_string()))
    );

    assert_eq!(
        format_windows_tray_notification(
            TrayBubbleMode::Full,
            false,
            1,
            None,
            "Tin nhắn mới",
        ),
        Some(("ctdozlite".to_string(), "Tin nhắn mới".to_string()))
    );
}

#[test]
fn issue303_be_vietnam_pro_rasterizes_all_tested_vietnamese_glyphs_on_cpu() {
    const REGULAR: &[u8] = include_bytes!("../src/assets/fonts/BeVietnamPro-Regular.ttf");
    const SEMIBOLD: &[u8] = include_bytes!("../src/assets/fonts/BeVietnamPro-SemiBold.ttf");

    let mut defs = FontDefinitions::empty();
    defs.font_data
        .insert("be_regular".to_string(), FontData::from_static(REGULAR));
    defs.font_data
        .insert("be_semibold".to_string(), FontData::from_static(SEMIBOLD));
    defs.families
        .insert(FontFamily::Proportional, vec!["be_regular".to_string()]);
    defs.families.insert(
        FontFamily::Name("semibold".into()),
        vec!["be_semibold".to_string()],
    );

    let ctx = egui::Context::default();
    ctx.set_fonts(defs);

    let test_chars = [
        'D', 'Đ', 'ạ', 'ợ', 'ầ', 'ụ', 'ể', 'x', 'ọ', 'ă', 'ư', 'C', 'n', 'đ', 'ủ',
    ];
    let sizes = [11.0_f32, 12.0, 13.0, 14.0, 15.0, 16.0];
    let families = [
        ("regular", FontFamily::Proportional),
        ("semibold", FontFamily::Name("semibold".into())),
    ];

    let _ = ctx.run(RawInput::default(), |ctx| {
        for (fam_name, fam) in &families {
            for &size in &sizes {
                for &ch in &test_chars {
                    let s = ch.to_string();
                    let galley = ctx.fonts(|f| {
                        f.layout_no_wrap(s.clone(), FontId::new(size, fam.clone()), Color32::WHITE)
                    });
                    assert!(
                        galley.rect.width() > 0.0 && galley.rect.height() > 0.0,
                        "empty layout rect for '{ch}' ({fam_name} {size}px)"
                    );
                    assert!(
                        galley.mesh_bounds.width() > 0.0 && galley.mesh_bounds.height() > 0.0,
                        "empty ink mesh_bounds for '{ch}' ({fam_name} {size}px)"
                    );
                }
            }
        }
    });
}

#[test]
fn issue304_extracts_clear_unreads_504_and_524_with_canonical_ids() {
    let dm_payload = json!({
        "clearUnreads": [
            { "idTo": "100200300", "lastMsgId": "789000111222" },
            { "idTo": "999", "lastMsgId": "789000111333", "type": 2, "sct": 1 },
            { "idTo": "0", "lastMsgId": "789000111444" },
            { "idTo": "100200301", "lastMsgId": "0" }
        ]
    });
    assert_eq!(
        extract_clear_unreads_with_default(&dm_payload, false),
        vec![ClearUnreadEvent {
            thread_id: "100200300".to_string(),
            is_group: false,
            last_msg_id: "789000111222".to_string(),
        }]
    );

    let group_payload = json!({
        "clearUnreads": [
            { "grid": "g445566778899", "lastMsgId": "888000111222", "isGroup": 1 }
        ]
    });
    assert_eq!(
        extract_clear_unreads_with_default(&group_payload, true),
        vec![ClearUnreadEvent {
            thread_id: "445566778899".to_string(),
            is_group: true,
            last_msg_id: "888000111222".to_string(),
        }]
    );

    let direct_524 = json!({
        "grid": "445566778899",
        "lastMsgId": "888000111333"
    });
    assert_eq!(
        extract_clear_unreads_with_default(&direct_524, true),
        vec![ClearUnreadEvent {
            thread_id: "445566778899".to_string(),
            is_group: true,
            last_msg_id: "888000111333".to_string(),
        }]
    );
}

#[test]
fn issue304_extracts_status_seen_events_502_and_522() {
    let payload_502 = json!({
        "seens": [
            { "fromUid": "11223344", "idTo": "11223344", "seenTime": 1_795_000_123_456_i64 }
        ]
    });
    let evs_502 = extract_status_seen_events(&payload_502, false);
    assert_eq!(evs_502.len(), 1);
    assert_eq!(evs_502[0].thread_id, "11223344");
    assert_eq!(evs_502[0].uid, "11223344");
    assert_eq!(evs_502[0].seen_ts, 1_795_000_123_456);

    let payload_522 = json!({
        "groupSeens": [
            { "grid": "g9988776655", "seenTime": 1_795_000_999_i64 }
        ]
    });
    let evs_522 = extract_status_seen_events(&payload_522, true);
    assert_eq!(evs_522.len(), 1);
    assert_eq!(evs_522[0].thread_id, "9988776655");
    assert_eq!(evs_522[0].seen_ts, 1_795_000_999);
}

#[test]
fn issue304_builds_official_seenv2_payload_for_1on1_and_group() {
    let incoming_dm = ChatMessage {
        id: "700000111222".into(),
        sender: "Partner".into(),
        text: "hello".into(),
        ts: 1_795_000_111_222,
        wire_ref: WireMessageRef {
            server_id: Some(json!("700000111222")),
            client_id: Some(json!("700000111221")),
            sender: Some(json!("555666777")),
            destination: Some(json!("111222333")),
            original_type: Some(json!("webchat")),
            st: Some(json!(1)),
            at: Some(json!(0)),
            cmd: Some(json!(501)),
            ts: Some(json!(1_795_000_111_222_i64)),
            ..Default::default()
        },
        ..Default::default()
    };

    let dm_thread = Thread {
        id: "555666777".into(),
        name: "Partner".into(),
        is_group: false,
        messages: vec![incoming_dm],
        ..Default::default()
    };
    let target_dm = seen_receipt_target_for_thread(&dm_thread, "111222333")
        .expect("1-1 incoming message should build SeenReceiptTarget");
    let (ep_dm, path_dm, body_dm) = build_seen_v2_request(&target_dm, "test-imei");
    assert_eq!(ep_dm, "chat");
    assert_eq!(path_dm, "/api/message/seenv2");
    assert_eq!(body_dm["imei"], "test-imei");
    let dm_infos: serde_json::Value =
        serde_json::from_str(body_dm["msgInfos"].as_str().unwrap_or("")).expect("valid msgInfos JSON");
    assert_eq!(dm_infos["senderId"], "555666777");
    assert_eq!(dm_infos["data"][0]["gmi"], "700000111222");
    assert_eq!(dm_infos["data"][0]["cmi"], "700000111221");
    assert_eq!(dm_infos["data"][0]["si"], "555666777");
    assert_eq!(dm_infos["data"][0]["di"], "0");
    assert_eq!(dm_infos["data"][0]["mt"], "webchat");
    assert_eq!(dm_infos["data"][0]["cmd"], 501);

    let incoming_grp = ChatMessage {
        id: "800000111222".into(),
        sender: "Member".into(),
        text: "hi group".into(),
        ts: 1_795_000_222_333,
        wire_ref: WireMessageRef {
            server_id: Some(json!("800000111222")),
            client_id: Some(json!("800000111220")),
            sender: Some(json!("555666777")),
            destination: Some(json!("g9988776655")),
            original_type: Some(json!("webchat")),
            cmd: Some(json!(521)),
            ..Default::default()
        },
        ..Default::default()
    };
    let grp_thread = Thread {
        id: "g9988776655".into(),
        name: "Group".into(),
        is_group: true,
        messages: vec![incoming_grp],
        ..Default::default()
    };
    let target_grp = seen_receipt_target_for_thread(&grp_thread, "111222333")
        .expect("group incoming message should build SeenReceiptTarget");
    let (ep_grp, path_grp, body_grp) = build_seen_v2_request(&target_grp, "test-imei");
    assert_eq!(ep_grp, "group");
    assert_eq!(path_grp, "/api/group/seenv2");
    let grp_infos: serde_json::Value =
        serde_json::from_str(body_grp["msgInfos"].as_str().unwrap_or("")).expect("valid group msgInfos");
    assert_eq!(grp_infos["grid"], "9988776655");
    assert_eq!(grp_infos["data"][0]["di"], "9988776655");

    let outgoing_only = Thread {
        id: "555666777".into(),
        name: "Partner".into(),
        is_group: false,
        messages: vec![
            ChatMessage {
                id: "900000000001".into(),
                is_outgoing: true,
                ..Default::default()
            },
            ChatMessage {
                id: "900000000002".into(),
                kind: MessageKind::System,
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    assert_eq!(seen_receipt_target_for_thread(&outgoing_only, "111222333"), None);
}

#[test]
fn popup_avatar_cache_key_ignores_cdn_query_rotation_and_skips_placeholders() {
    let url_a = "https://s120-26-ava-talk.zadn.vn/3/05d5b57b4ade426c40e04cc1ed41cbbb.jpg?key=Unblm2LSydTJYtvrUBDEdg&time=1802230813";
    let url_b = "https://s120-26-ava-talk.zadn.vn/3/05d5b57b4ade426c40e04cc1ed41cbbb.jpg?key=CtoF59A3Eokev4KaaKj7tw&time=1802255352";
    let expected = Some("avt_ed6d33cdaeda2ac45cb6cbff759b35d5".to_string());
    assert_eq!(avatar_cache_key(url_a), expected);
    assert_eq!(avatar_cache_key(url_b), expected);

    assert_eq!(avatar_cache_key(""), None);
    assert_eq!(avatar_cache_key("   "), None);
    assert_eq!(
        avatar_cache_key("https://s120-ava-talk.zadn.vn/default"),
        None
    );
    assert_eq!(
        avatar_cache_key("https://example.com/default_avatar.png"),
        None
    );
    assert_eq!(
        avatar_cache_key("https://example.com/avatar_default.png"),
        None
    );
    assert_eq!(
        avatar_cache_key("multi:3;Alice|https://s120-ava-talk.zadn.vn/a.jpg"),
        None
    );
}

#[test]
fn resolve_popup_avatar_url_uses_thread_fallback_and_respects_masking() {
    let thread_url = "https://s120-26-ava-talk.zadn.vn/3/05d5b57b4ade426c40e04cc1ed41cbbb.jpg?key=AAA";
    let popup_url = "https://s120-26-ava-talk.zadn.vn/3/custom.jpg?key=BBB";
    let threads = vec![Thread {
        id: "378702083183087169".into(),
        name: "Trợ lý Kiki".into(),
        avatar: Some(thread_url.into()),
        ..Default::default()
    }];

    assert_eq!(
        resolve_popup_avatar_url(false, Some(popup_url), "378702083183087169", &threads),
        Some(popup_url.to_string())
    );
    assert_eq!(
        resolve_popup_avatar_url(false, None, "378702083183087169", &threads),
        Some(thread_url.to_string())
    );
    assert_eq!(
        resolve_popup_avatar_url(false, Some("  "), "378702083183087169", &threads),
        Some(thread_url.to_string())
    );
    assert_eq!(
        resolve_popup_avatar_url(true, Some(popup_url), "378702083183087169", &threads),
        None
    );
    assert_eq!(
        resolve_popup_avatar_url(true, None, "378702083183087169", &threads),
        None
    );
}

#[test]
fn voice_extracts_voice_aac_success_and_file_done_controls() {
    let payload = json!({
        "controls": [
            {
                "content": {
                    "act_type": "voice_aac_success",
                    "fileId": 99112233_u64,
                    "data": {
                        "5": "https://cdn.zalo/voice/a.amr",
                        "6": "https://cdn.zalo/voice/a.aac"
                    }
                }
            },
            {
                "content": {
                    "act_type": "file_done",
                    "fileId": "445566",
                    "data": "{\"url\":\"https://cdn.zalo/file/doc.pdf\"}"
                }
            },
            {
                "content": {
                    "act_type": "video_done",
                    "fileId": "778899",
                    "data": { "url": "https://cdn.zalo/video/v.mp4" }
                }
            }
        ]
    });

    let items = extract_async_upload_controls(&payload);
    assert_eq!(
        items,
        vec![
            AsyncUploadDone {
                file_id: "99112233".into(),
                primary_url: "https://cdn.zalo/voice/a.amr".into(),
                aac_url: Some("https://cdn.zalo/voice/a.aac".into()),
            },
            AsyncUploadDone {
                file_id: "445566".into(),
                primary_url: "https://cdn.zalo/file/doc.pdf".into(),
                aac_url: None,
            },
            AsyncUploadDone {
                file_id: "778899".into(),
                primary_url: "https://cdn.zalo/video/v.mp4".into(),
                aac_url: None,
            },
        ]
    );
}

#[test]
fn voice_forward_commit_params_match_1on1_and_group_contract() {
    let dm = build_native_voice_forward_params(&NativeVoiceForward {
        clean_target: "12345678",
        is_group: false,
        client_id: 1_797_355_005_571,
        imei: "imei-1",
        voice_url: "https://cdn.zalo/v.amr",
        m4a_url: "https://cdn.zalo/v.aac",
        file_size: 4096,
        duration_ms: 7000,
    });
    assert_eq!(dm["toId"], "12345678");
    assert_eq!(dm["msgType"], 3);
    assert_eq!(dm["clientId"], "1797355005571");
    let dm_info: serde_json::Value =
        serde_json::from_str(dm["msgInfo"].as_str().unwrap_or("")).expect("dm msgInfo json");
    assert_eq!(dm_info["voiceUrl"], "https://cdn.zalo/v.amr");
    assert_eq!(dm_info["m4aUrl"], "https://cdn.zalo/v.aac");
    assert_eq!(dm_info["fileSize"], 4096);
    assert_eq!(dm_info["duration"], 7000);

    let grp = build_native_voice_forward_params(&NativeVoiceForward {
        clean_target: "987654321",
        is_group: true,
        client_id: 1_797_355_009_000,
        imei: "imei-1",
        voice_url: "https://cdn.zalo/g.aac",
        m4a_url: "",
        file_size: 2048,
        duration_ms: 3000,
    });
    assert_eq!(grp["grid"], "987654321");
    assert_eq!(grp["visibility"], 0);
    assert_eq!(grp["msgType"], 3);
    let grp_info: serde_json::Value =
        serde_json::from_str(grp["msgInfo"].as_str().unwrap_or("")).expect("grp msgInfo json");
    assert_eq!(grp_info["m4aUrl"], "https://cdn.zalo/g.aac");
}

#[test]
fn voice_duration_secs_handles_ms_seconds_nested_params_and_title_fallback() {
    let msg_ms = ChatMessage {
        history_source: Some(json!({ "duration": 7000 })),
        ..Default::default()
    };
    assert_eq!(voice_duration_secs(&msg_ms), Some(7));

    let msg_short_ms = ChatMessage {
        history_source: Some(json!({ "duration": 1610 })),
        ..Default::default()
    };
    assert_eq!(voice_duration_secs(&msg_short_ms), Some(1));

    let msg_secs = ChatMessage {
        history_source: Some(json!({ "params": "{\"duration\":12}" })),
        ..Default::default()
    };
    assert_eq!(voice_duration_secs(&msg_secs), Some(12));

    let msg_title = ChatMessage {
        link_title: Some("Tin nhắn thoại (00:07)".into()),
        ..Default::default()
    };
    assert_eq!(voice_duration_secs(&msg_title), Some(7));

    let msg_unknown = ChatMessage::default();
    assert_eq!(voice_duration_secs(&msg_unknown), None);

    let resp = json!({
        "error_code": 0,
        "data": {
            "msgId": "8800112233",
            "6": "https://cdn.zalo/voice/sent.aac"
        }
    });
    let parsed = parse_voice_send_response(&resp, 1_797_355_005_571, 7)
        .expect("valid voice send response");
    assert_eq!(parsed.kind, MessageKind::Voice);
    assert_eq!(parsed.id, "8800112233");
    assert_eq!(
        parsed.link_url.as_deref(),
        Some("https://cdn.zalo/voice/sent.aac")
    );
    assert_eq!(voice_duration_secs(&parsed), Some(7));
}

#[test]
fn voice_sqlite_roundtrip_preserves_kind_and_duration() {
    let mut store = MessageStore::open(":memory:").expect("open in-memory store");
    let voice_msg = ChatMessage {
        id: "8899001122".into(),
        client_message_id: "1797355005571".into(),
        sender: "Tôi".into(),
        text: "[Tin nhắn thoại]".into(),
        time: "00:10".into(),
        is_outgoing: true,
        ts: 1_797_355_005_571,
        kind: MessageKind::Voice,
        link_url: Some("https://cdn.zalo/voice/roundtrip.aac".into()),
        link_title: Some("Tin nhắn thoại (00:07)".into()),
        link_src: Some("Thoại Zalo".into()),
        history_source: Some(json!({ "duration": 7000 })),
        ..Default::default()
    };
    let thread = Thread {
        id: "3226508141940973766".into(),
        name: "Partner".into(),
        messages: vec![voice_msg],
        ..Default::default()
    };

    persist_threads(&mut store, &[thread]).expect("persist voice thread");

    let mut hydrated = Vec::new();
    store
        .hydrate_threads(&mut hydrated, 20)
        .expect("hydrate voice thread");
    assert_eq!(hydrated.len(), 1);
    assert_eq!(hydrated[0].messages.len(), 1);
    let loaded = &hydrated[0].messages[0];
    assert_eq!(loaded.kind, MessageKind::Voice);
    assert_eq!(loaded.link_src.as_deref(), Some("Thoại Zalo"));
    assert_eq!(
        loaded.link_url.as_deref(),
        Some("https://cdn.zalo/voice/roundtrip.aac")
    );
    assert_eq!(voice_duration_secs(loaded), Some(7));
}

#[test]
fn voice_sqlite_heals_stale_video_titled_incoming_voice_and_preserves_duration() {
    let mut store = MessageStore::open(":memory:").expect("open in-memory store");
    let seed_thread = Thread {
        id: "3910832277430553325".into(),
        name: "Partner".into(),
        ..Default::default()
    };
    persist_threads(&mut store, &[seed_thread]).expect("seed thread");

    store
        .conn
        .execute(
            "INSERT INTO messages (msg_id, thread_id, sender_id, sender_name, text, msg_type, ts, is_outgoing, raw_json, cli_msg_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            rusqlite::params![
                "8602726040986",
                "3910832277430553325",
                "3910832277430553325",
                "Partner",
                "https://f2-voice-aac-dl.zdn.vn/3910832277430553325/cb1c29b21c49fe17a758.aac",
                "chat.voice",
                1_797_357_844_091_i64,
                0_i64,
                r#"{"cli_msg_id":"1797357835578","link_src":"Thoại Zalo","link_title":"Video","link_url":"https://f2-voice-aac-dl.zdn.vn/3910832277430553325/cb1c29b21c49fe17a758.aac"}"#,
                "1797357835578",
            ],
        )
        .expect("insert stale voice row");

    let mut healed = Vec::new();
    store
        .hydrate_threads(&mut healed, 20)
        .expect("hydrate stale voice row");
    assert_eq!(healed.len(), 1);
    let repaired = &healed[0].messages[0];
    assert_eq!(repaired.kind, MessageKind::Voice);
    assert_eq!(repaired.text, "[Tin nhắn thoại]");
    assert_eq!(repaired.link_title.as_deref(), Some("Tin nhắn thoại"));
    assert_eq!(repaired.link_src.as_deref(), Some("Thoại Zalo"));

    let mut store2 = MessageStore::open(":memory:").expect("open second in-memory store");
    let voice_with_ms = ChatMessage {
        id: "8602726040999".into(),
        client_message_id: "1797357845000".into(),
        sender: "Partner".into(),
        text: "[Tin nhắn thoại]".into(),
        time: "01:05".into(),
        is_outgoing: false,
        ts: 1_797_357_845_000,
        kind: MessageKind::Voice,
        link_url: Some("https://f2-voice-aac-dl.zdn.vn/3910832277430553325/sample.aac".into()),
        link_title: Some("Tin nhắn thoại".into()),
        link_src: Some("Thoại Zalo".into()),
        history_source: Some(json!({ "duration": 6000 })),
        ..Default::default()
    };
    let thread2 = Thread {
        id: "3910832277430553325".into(),
        name: "Partner".into(),
        messages: vec![voice_with_ms],
        ..Default::default()
    };
    persist_threads(&mut store2, &[thread2]).expect("persist voice with ms");

    let mut hydrated2 = Vec::new();
    store2
        .hydrate_threads(&mut hydrated2, 20)
        .expect("hydrate voice with ms");
    assert_eq!(voice_duration_secs(&hydrated2[0].messages[0]), Some(6));
}
