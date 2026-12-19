use serde_json::json;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use olaz::chat::{
    extract_oa_rich_card, is_allowed_zinstant_url, parse_zinstant_html, ChatMessage, OaRichCard,
};
use olaz::message_model::{MessageKind, WireMessageRef};
use olaz::store::{MessageStore, StoredMessage};

fn temp_db_path(tag: &str) -> std::path::PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "ctdz-zinst-{tag}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("history.db")
}

#[test]
fn bundle_data_post_extracts_banner_title_desc_and_url_without_network() {
    let params = json!({
        "item": {
            "zinstantdata_id": "templateId=15573",
            "data_url": "https://fixture.zadn.vn/static/fixture/demo",
            "bundle_data": json!({
                "post": {
                    "thumbnail": "https://fixture.zadn.vn/cover.jpg",
                    "title": "📢 Bản tin minh họa",
                    "description": "✨ Nội dung minh họa.",
                    "url": "https://example.invalid/post/demo"
                },
                "items": []
            }).to_string()
        },
        "customMsg": {
            "msg": { "vi": "📢 Bản tin minh họa" }
        }
    });
    let raw = json!({ "params": params.to_string() });
    let card = extract_oa_rich_card("chat.webcontent", Some(&raw)).unwrap();
    assert_eq!(
        card.banner_thumb.as_deref(),
        Some("https://fixture.zadn.vn/cover.jpg")
    );
    assert_eq!(
        card.title.as_deref(),
        Some("📢 Bản tin minh họa")
    );
    assert_eq!(
        card.description.as_deref(),
        Some("✨ Nội dung minh họa.")
    );
    assert_eq!(
        card.url.as_deref(),
        Some("https://example.invalid/post/demo")
    );
    assert!(!card.needs_zinstant_hydrate());
}

#[test]
fn zinstant_pc_url_detection_and_host_allowlist() {
    let data_url = "https://fixture.zadn.vn/static/fixture/demo?data=html";
    let params = json!({
        "item": {
            "data_type": 2,
            "data_url": "https://fixture.zadn.vn/static/fixture/demo"
        },
        "pcItem": {
            "data_type": 4,
            "data_url": data_url
        },
        "customMsg": {
            "msg": { "vi": "✨ Nâng cao an toàn với Zalo" }
        }
    });
    let raw = json!({ "params": params.to_string() });
    let card = extract_oa_rich_card("chat.webcontent", Some(&raw)).unwrap();
    assert_eq!(card.zinstant_html_url.as_deref(), Some(data_url));
    assert!(card.needs_zinstant_hydrate());

    assert!(is_allowed_zinstant_url(data_url));
    assert!(is_allowed_zinstant_url("https://zadn.vn/test?data=html"));
    assert!(!is_allowed_zinstant_url("http://zinst-stc.zadn.vn/test"));
    assert!(!is_allowed_zinstant_url("https://evil.example/test"));
    assert!(!is_allowed_zinstant_url(
        "https://user@zinst-stc.zadn.vn/test"
    ));
}

#[test]
fn parse_zinstant_html_extracts_single_and_multi_button_templates() {
    let html_single = r#"<!DOCTYPE html>
<html><head>
<style>
._z_banner { width: 100%; content: url(https://fixture.zadn.vn/upload/media/fixture/banner.webp); }
</style>
<zinstant-attr-theme>[{"_z_content":{"data-click-data":"https://example.invalid/video/demo"},"_z_btn1":{"data-click-data":"https://example.invalid/video/demo"}}]</zinstant-attr-theme>
</head><body>
<div id="content" class="bg-primary _z_content">
  <div id="banner"><img id="img_banner" class="banner _z_banner"></div>
  <p id="title">✨ Nâng cao an toàn cùng Zalo</p>
  <div id="messages">
    <p class="message">Zalo luôn nỗ lực bảo vệ bạn:</p>
    <p class="message">• <b>Khi nhắn tin với người lạ</b>: Chú ý cảnh báo.</p>
    <p class="message">• <b>Khi nhận mã xác thực</b>: Giữ bí mật cho riêng mình.</p>
  </div>
  <div id="buttons">
    <div id="button_1" class="bg-blue _z_btn1"><p class="title">Xem video</p></div>
  </div>
  <div id="ReactionContainer"></div>
</div></body></html>"#;

    let base = OaRichCard {
        card_type: "webcontent".to_string(),
        description: Some("✨ Nâng cao an toàn với Zalo".to_string()),
        zinstant_html_url: Some("https://fixture.zadn.vn/a?data=html".to_string()),
        ..Default::default()
    };
    let parsed = parse_zinstant_html(html_single, &base).unwrap();
    assert_eq!(
        parsed.banner_thumb.as_deref(),
        Some("https://fixture.zadn.vn/upload/media/fixture/banner.webp")
    );
    assert_eq!(
        parsed.title.as_deref(),
        Some("✨ Nâng cao an toàn cùng Zalo")
    );
    let desc = parsed.description.as_deref().unwrap();
    assert!(desc.contains("• Khi nhắn tin với người lạ: Chú ý cảnh báo."));
    assert!(desc.contains("• Khi nhận mã xác thực: Giữ bí mật cho riêng mình."));
    assert_eq!(parsed.buttons.len(), 1);
    assert_eq!(parsed.buttons[0].label, "Xem video");
    assert_eq!(
        parsed.buttons[0].url.as_deref(),
        Some("https://example.invalid/video/demo")
    );
    assert!(!parsed.needs_zinstant_hydrate());

    let html_multi = r#"<!DOCTYPE html>
<html><head>
<link rel="preload" href="https://fixture.zadn.vn/zds/v1.0.9/zds_ic_sticker_solid_24.png" type="image/png">
<link rel="preload" href="https://fixture.zadn.vn/upload/media/fixture/banner.jpg" type="image/jpeg">
<zinstant-attr-theme>[{"_z_content":{"data-click-data":"{&quot;url&quot;:&quot;https://example.invalid/stickers/demo&quot;}"},"_z_b1":{"data-click-data":"https://example.invalid/stickers/demo"},"_z_b2":{"data-click-data":"https://example.invalid/links/demo"}}]</zinstant-attr-theme>
</head><body>
<div id="content" class="bg-primary _z_content">
  <div id="banner"><img id="img_banner" class="banner"></div>
  <div id="messages">
    <p class="message">Chào mừng Ngày Văn hóa Việt Nam:</p>
    <p class="message">• <b>Bộ sticker</b>: Âm thanh ba miền.</p>
  </div>
  <div id="buttons">
    <div id="button_1" class="button _z_b1"><p>Tải bộ sticker</p></div>
    <div id="button_2" class="button _z_b2"><p>Khám phá video</p></div>
  </div>
</div></body></html>"#;

    let parsed_multi = parse_zinstant_html(html_multi, &base).unwrap();
    assert_eq!(
        parsed_multi.banner_thumb.as_deref(),
        Some("https://fixture.zadn.vn/upload/media/fixture/banner.jpg")
    );
    assert_eq!(
        parsed_multi.url.as_deref(),
        Some("https://example.invalid/stickers/demo")
    );
    assert_eq!(parsed_multi.buttons.len(), 2);
    assert_eq!(parsed_multi.buttons[0].label, "Tải bộ sticker");
    assert_eq!(parsed_multi.buttons[1].label, "Khám phá video");
    assert_eq!(
        parsed_multi.buttons[1].url.as_deref(),
        Some("https://example.invalid/links/demo")
    );
}

#[test]
fn effective_oa_card_upgrades_bare_cached_message_and_persists_in_store() {
    let data_url = "https://fixture.zadn.vn/static/fixture/demo?data=html";
    let params = json!({
        "pcItem": { "data_type": 4, "data_url": data_url },
        "customMsg": { "msg": { "vi": "✨ Nâng cao an toàn với Zalo" } }
    });
    let mut fields = BTreeMap::new();
    fields.insert("content".to_string(), json!({ "params": params.to_string() }));
    let msg = ChatMessage {
        kind: MessageKind::WebContent,
        wire_ref: WireMessageRef {
            original_type: Some(json!("chat.webcontent")),
            fields,
            ..Default::default()
        },
        id: "msg_zinst_1".to_string(),
        sender: "Zalo".to_string(),
        text: "✨ Nâng cao an toàn với Zalo".to_string(),
        oa_card: Some(OaRichCard {
            card_type: "webcontent".to_string(),
            description: Some("✨ Nâng cao an toàn với Zalo".to_string()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let upgraded = msg.effective_oa_card().unwrap();
    assert_eq!(upgraded.zinstant_html_url.as_deref(), Some(data_url));
    assert!(upgraded.needs_zinstant_hydrate());

    let db_path = temp_db_path("store");
    let mut store = MessageStore::open(db_path.to_str().unwrap()).unwrap();
    store
        .upsert_message(&StoredMessage {
            msg_id: "msg_zinst_1".to_string(),
            thread_id: "995144610173421775".to_string(),
            sender_id: "Zalo".to_string(),
            sender_name: "Zalo".to_string(),
            text: "✨ Nâng cao an toàn với Zalo".to_string(),
            msg_type: "chat.webcontent".to_string(),
            ts: 1795943350988,
            is_outgoing: false,
            raw_json: json!({ "oa_card": upgraded }).to_string(),
        })
        .unwrap();

    let mut hydrated = upgraded.clone();
    hydrated.banner_thumb = Some("https://fixture.zadn.vn/upload/banner.webp".to_string());
    hydrated.title = Some("✨ Nâng cao an toàn cùng Zalo".to_string());
    assert!(store.update_message_oa_card("msg_zinst_1", &hydrated).unwrap());

    let loaded = store.messages_for("995144610173421775", 10).unwrap();
    assert_eq!(loaded.len(), 1);
    let raw_val: serde_json::Value = serde_json::from_str(&loaded[0].raw_json).unwrap();
    let roundtrip: OaRichCard = serde_json::from_value(raw_val["oa_card"].clone()).unwrap();
    assert_eq!(
        roundtrip.banner_thumb.as_deref(),
        Some("https://fixture.zadn.vn/upload/banner.webp")
    );
    assert_eq!(
        roundtrip.title.as_deref(),
        Some("✨ Nâng cao an toàn cùng Zalo")
    );
    let _ = std::fs::remove_dir_all(db_path.parent().unwrap());
}

#[test]
fn merge_thread_into_upgrades_missing_and_bare_oa_card() {
    use olaz::chat::{merge_thread_into, OaCardButton, Thread};

    let rich_card = OaRichCard {
        card_type: "webcontent".to_string(),
        banner_thumb: Some("https://fixture.zadn.vn/cover#439611280".to_string()),
        title: Some("📢 Cập nhật dữ liệu định kỳ".to_string()),
        description: Some("Chi tiết bản cập nhật.".to_string()),
        url: Some("https://example.invalid/oa/post".to_string()),
        buttons: vec![OaCardButton {
            label: "Xem thêm".to_string(),
            url: Some("https://example.invalid/oa/post".to_string()),
            action: None,
        }],
        zinstant_html_url: Some("https://fixture.zadn.vn/static/item?data=html".to_string()),
        ..Default::default()
    };
    let bare_card = OaRichCard {
        card_type: "webcontent".to_string(),
        description: Some("📢 Cập nhật 2".to_string()),
        ..Default::default()
    };

    let mut target = Thread {
        id: "oa_thread_1".to_string(),
        name: "Official Account Demo".to_string(),
        messages: vec![
            ChatMessage {
                id: "oa_msg_1".to_string(),
                sender: "Official Account Demo".to_string(),
                text: "📢 Cập nhật dữ liệu định kỳ".to_string(),
                ts: 1_794_975_144_719,
                kind: MessageKind::Text,
                oa_card: None,
                ..Default::default()
            },
            ChatMessage {
                id: "oa_msg_2".to_string(),
                sender: "Official Account Demo".to_string(),
                text: "📢 Cập nhật 2".to_string(),
                ts: 1_794_975_150_000,
                kind: MessageKind::WebContent,
                oa_card: Some(bare_card.clone()),
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    let mut rich_card_2 = rich_card.clone();
    rich_card_2.title = Some("📢 Cập nhật 2".to_string());
    let incoming = Thread {
        id: "oa_thread_1".to_string(),
        name: "Official Account Demo".to_string(),
        messages: vec![
            ChatMessage {
                id: "oa_msg_1".to_string(),
                sender: "Official Account Demo".to_string(),
                text: "📢 Cập nhật dữ liệu định kỳ".to_string(),
                ts: 1_794_975_144_719,
                kind: MessageKind::WebContent,
                oa_card: Some(rich_card.clone()),
                ..Default::default()
            },
            ChatMessage {
                id: "oa_msg_2".to_string(),
                sender: "Official Account Demo".to_string(),
                text: "📢 Cập nhật 2".to_string(),
                ts: 1_794_975_150_000,
                kind: MessageKind::WebContent,
                oa_card: Some(rich_card_2.clone()),
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    merge_thread_into(&mut target, incoming, false);
    assert_eq!(target.messages[0].kind, MessageKind::WebContent);
    assert_eq!(target.messages[0].oa_card.as_ref(), Some(&rich_card));
    assert_eq!(target.messages[1].oa_card.as_ref(), Some(&rich_card_2));

    let downgrade = Thread {
        id: "oa_thread_1".to_string(),
        name: "Official Account Demo".to_string(),
        messages: vec![ChatMessage {
            id: "oa_msg_2".to_string(),
            sender: "Official Account Demo".to_string(),
            text: "📢 Cập nhật 2".to_string(),
            ts: 1_794_975_150_000,
            kind: MessageKind::WebContent,
            oa_card: Some(bare_card),
            ..Default::default()
        }],
        ..Default::default()
    };
    merge_thread_into(&mut target, downgrade, false);
    assert_eq!(target.messages[1].oa_card.as_ref(), Some(&rich_card_2));
}

#[test]
fn merge_thread_into_preserves_banner_only_link_thumb_without_link_url() {
    use olaz::chat::{merge_thread_into, Thread};

    let mut target = Thread {
        id: "oa_thread_banner".to_string(),
        name: "Hệ thống".to_string(),
        messages: vec![ChatMessage {
            id: "banner_msg_1".to_string(),
            sender: "Hệ thống".to_string(),
            text: "Thông báo đăng nhập".to_string(),
            ts: 1_794_000_000_000,
            ..Default::default()
        }],
        ..Default::default()
    };

    let incoming = Thread {
        id: "oa_thread_banner".to_string(),
        name: "Hệ thống".to_string(),
        messages: vec![ChatMessage {
            id: "banner_msg_1".to_string(),
            sender: "Hệ thống".to_string(),
            text: "Thông báo đăng nhập".to_string(),
            ts: 1_794_000_000_000,
            link_url: None,
            link_thumb: Some("https://example.invalid/banner.png".to_string()),
            link_title: Some("Thông báo đăng nhập".to_string()),
            link_desc: Some("Chi tiết thiết bị".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    };

    merge_thread_into(&mut target, incoming, false);
    let m = &target.messages[0];
    assert_eq!(
        m.link_thumb.as_deref(),
        Some("https://example.invalid/banner.png")
    );
    let synthesized = m.effective_oa_card().unwrap();
    assert_eq!(synthesized.card_type, "banner");
    assert_eq!(
        synthesized.banner_thumb.as_deref(),
        Some("https://example.invalid/banner.png")
    );
    assert_eq!(synthesized.description.as_deref(), Some("Chi tiết thiết bị"));
}

#[test]
fn sqlite_upsert_does_not_clobber_richer_oa_card_and_updates_zinstant_siblings() {
    use olaz::chat::OaCardButton;
    use olaz::store::StoredThread;

    let mut store = MessageStore::open(":memory:").unwrap();
    let tid = "oa_sqlite_thread".to_string();
    store
        .upsert_thread(&StoredThread {
            thread_id: tid.clone(),
            name: "OA Test".to_string(),
            is_group: false,
            last_ts: 1_795_000_000_000,
            vanish_duration_sec: 0,
            vanish_started_at_sec: 0,
            last_read_msg_id: String::new(),
        })
        .unwrap();

    let zurl = "https://fixture.zadn.vn/static/shared-item?data=html".to_string();
    let rich = OaRichCard {
        card_type: "webcontent".to_string(),
        banner_thumb: Some("https://fixture.zadn.vn/banner.webp".to_string()),
        title: Some("Tiêu đề đầy đủ".to_string()),
        description: Some("Nội dung chi tiết".to_string()),
        url: Some("https://example.invalid/article".to_string()),
        buttons: vec![OaCardButton {
            label: "Mở bài viết".to_string(),
            url: Some("https://example.invalid/article".to_string()),
            action: None,
        }],
        zinstant_html_url: Some(zurl.clone()),
        ..Default::default()
    };
    store
        .upsert_message(&StoredMessage {
            msg_id: "srv_1".to_string(),
            thread_id: tid.clone(),
            sender_id: "oa".to_string(),
            sender_name: "OA Test".to_string(),
            text: "Tiêu đề đầy đủ".to_string(),
            msg_type: "chat.webcontent".to_string(),
            ts: 1_795_000_000_000,
            is_outgoing: false,
            raw_json: json!({ "oa_card": rich }).to_string(),
        })
        .unwrap();

    let bare = OaRichCard {
        card_type: "webcontent".to_string(),
        description: Some("Bare".to_string()),
        zinstant_html_url: Some(zurl.clone()),
        ..Default::default()
    };
    store
        .upsert_message(&StoredMessage {
            msg_id: "srv_1".to_string(),
            thread_id: tid.clone(),
            sender_id: "oa".to_string(),
            sender_name: "OA Test".to_string(),
            text: "Bare".to_string(),
            msg_type: "chat.webcontent".to_string(),
            ts: 1_795_000_000_000,
            is_outgoing: false,
            raw_json: json!({ "oa_card": bare }).to_string(),
        })
        .unwrap();

    let mut threads = Vec::new();
    store.hydrate_threads(&mut threads, 20).unwrap();
    let hydrated_card = threads[0].messages[0].oa_card.as_ref().unwrap();
    assert_eq!(hydrated_card.banner_thumb.as_deref(), Some("https://fixture.zadn.vn/banner.webp"));
    assert_eq!(hydrated_card.buttons.len(), 1);

    let shared_zurl = "https://fixture.zadn.vn/static/sibling?data=html".to_string();
    let bare_sib = OaRichCard {
        card_type: "webcontent".to_string(),
        description: Some("Sibling".to_string()),
        zinstant_html_url: Some(shared_zurl.clone()),
        ..Default::default()
    };
    for (mid, ts) in [
        ("sib_a", 1_795_100_000_000_i64),
        ("sib_b", 1_795_200_000_000_i64),
    ] {
        store
            .upsert_message(&StoredMessage {
                msg_id: mid.to_string(),
                thread_id: tid.clone(),
                sender_id: "oa".to_string(),
                sender_name: "OA Test".to_string(),
                text: "Sibling".to_string(),
                msg_type: "chat.webcontent".to_string(),
                ts,
                is_outgoing: false,
                raw_json: json!({ "oa_card": bare_sib }).to_string(),
            })
            .unwrap();
    }

    let mut enriched_sib = bare_sib;
    enriched_sib.banner_thumb = Some("https://fixture.zadn.vn/sib-banner.jpg".to_string());
    enriched_sib.title = Some("Sibling đầy đủ".to_string());
    assert!(store.update_message_oa_card("sib_a", &enriched_sib).unwrap());

    let mut rehydrated = Vec::new();
    store.hydrate_threads(&mut rehydrated, 20).unwrap();
    for mid in ["sib_a", "sib_b"] {
        let msg = rehydrated[0]
            .messages
            .iter()
            .find(|m| m.id == mid)
            .unwrap();
        assert_eq!(
            msg.oa_card.as_ref().and_then(|c| c.banner_thumb.as_deref()),
            Some("https://fixture.zadn.vn/sib-banner.jpg")
        );
    }
}

#[test]
fn oa_card_headline_and_copy_helpers_handle_bare_webcontent_and_crlf() {
    use olaz::gui::{
        classify_oa_banner_state, normalize_oa_card_copy, oa_card_has_banner,
        resolve_oa_card_header, OaBannerState,
    };

    assert_eq!(
        normalize_oa_card_copy("  Dòng 1\r\n\r\n\r\n  Dòng 2 \r Dòng 3  "),
        "Dòng 1\n\nDòng 2\nDòng 3"
    );

    let card = OaRichCard {
        card_type: "webcontent".to_string(),
        banner_thumb: Some("https://example.invalid/abc#439611280".to_string()),
        title: Some("📢 Bản tin OA".to_string()),
        description: Some("Đoạn 1\r\n\r\nĐoạn 2".to_string()),
        url: Some("https://example.invalid/d?id=1".to_string()),
        ..Default::default()
    };
    assert!(oa_card_has_banner(&card));
    let (banner, title, desc, skip_first) = resolve_oa_card_header(&card);
    assert_eq!(banner, Some("https://example.invalid/abc#439611280"));
    assert_eq!(title, Some("📢 Bản tin OA"));
    assert_eq!(desc, Some("Đoạn 1\r\n\r\nĐoạn 2"));
    assert!(!skip_first);

    assert_eq!(
        classify_oa_banner_state(true, true, true),
        OaBannerState::Loaded
    );
    assert_eq!(
        classify_oa_banner_state(false, false, false),
        OaBannerState::Loading
    );
    assert_eq!(
        classify_oa_banner_state(false, true, false),
        OaBannerState::Retrying
    );
    assert_eq!(
        classify_oa_banner_state(false, true, true),
        OaBannerState::Failed
    );
}
