use olaz::chat::{merge_thread_into, ChatMessage, MediaGroupLayout, Thread};
use olaz::gui::{sync_report_has_issue, sync_sidebar_tooltip};
use olaz::history_sync::{PhoneSyncProtocol, PhoneSyncReport};
use olaz::store::{MessageStore, StoredMessage, StoredThread};
use olaz::sync_proto::{
    sync2_message_to_stored_message, Sync2Attach, Sync2MessageRecord, Sync2MetaData, ZNoiseIdMap,
};
use olaz::sync_state::{SyncFailureReason, SyncProgressSnapshot, SyncSessionStep};

#[test]
fn hydrate_preserves_three_synced_photos_in_one_second_burst_without_media_group() {
    let mut store = MessageStore::open(":memory:").expect("open memory store");
    let thread_id = "3226508141940973766";
    let thread = StoredThread {
        thread_id: thread_id.into(),
        name: "Đtc".into(),
        is_group: false,
        last_ts: 1_796_926_851_917,
        ..Default::default()
    };
    let rows = vec![
        StoredMessage {
            msg_id: "8584583670959".into(),
            thread_id: thread_id.into(),
            sender_id: "769390114667130285".into(),
            sender_name: "Đỗ Thành".into(),
            text: "[Hình ảnh] ".into(),
            msg_type: "chat.photo".into(),
            ts: 1_796_926_851_027,
            is_outgoing: true,
            raw_json: r#"{"link_src":"Hình ảnh Zalo","link_thumb":"https://photo-stal-30.zdn.vn/no/p1.jpg","link_url":"https://photo-stal-30.zdn.vn/no/p1.jpg"}"#.into(),
        },
        StoredMessage {
            msg_id: "8584583675698".into(),
            thread_id: thread_id.into(),
            sender_id: "769390114667130285".into(),
            sender_name: "Đỗ Thành".into(),
            text: "[Hình ảnh] ".into(),
            msg_type: "chat.photo".into(),
            ts: 1_796_926_851_706,
            is_outgoing: true,
            raw_json: r#"{"link_src":"Hình ảnh Zalo","link_thumb":"https://photo-stal-8.zdn.vn/no/p2.jpg","link_url":"https://photo-stal-8.zdn.vn/no/p2.jpg"}"#.into(),
        },
        StoredMessage {
            msg_id: "8584583676783".into(),
            thread_id: thread_id.into(),
            sender_id: "769390114667130285".into(),
            sender_name: "Đỗ Thành".into(),
            text: "[Hình ảnh] ".into(),
            msg_type: "chat.photo".into(),
            ts: 1_796_926_851_917,
            is_outgoing: true,
            raw_json: r#"{"link_src":"Hình ảnh Zalo","link_thumb":"https://photo-stal-27.zdn.vn/no/p3.jpg","link_url":"https://photo-stal-27.zdn.vn/no/p3.jpg"}"#.into(),
        },
    ];
    store
        .upsert_sync_batch(&[thread], &rows)
        .expect("upsert 3 album photos");

    let mut hydrated = Thread {
        id: thread_id.into(),
        name: "Đtc".into(),
        ..Default::default()
    };
    store
        .hydrate_single_thread(&mut hydrated, 50)
        .expect("hydrate_single_thread");

    assert_eq!(hydrated.messages.len(), 3);
    assert_eq!(hydrated.messages[0].id, "8584583670959");
    assert_eq!(hydrated.messages[1].id, "8584583675698");
    assert_eq!(hydrated.messages[2].id, "8584583676783");
    assert_eq!(
        hydrated.messages[0].link_url.as_deref(),
        Some("https://photo-stal-30.zdn.vn/no/p1.jpg")
    );
    assert_eq!(
        hydrated.messages[1].link_url.as_deref(),
        Some("https://photo-stal-8.zdn.vn/no/p2.jpg")
    );
    assert_eq!(
        hydrated.messages[2].link_url.as_deref(),
        Some("https://photo-stal-27.zdn.vn/no/p3.jpg")
    );
}

#[test]
fn sync2_photo_preserves_media_group_and_media_size_through_sqlite_hydrate() {
    let self_uid = "769390114667130285";
    let thread_id = "3226508141940973766";
    let partition = format!("oneone/{thread_id}");
    let noise_map = ZNoiseIdMap::default();
    let specs = [
        (
            "8584583670959",
            1_796_926_849_554_u64,
            0_u32,
            512_u32,
            512_u32,
            "https://photo-stal-30.zdn.vn/no/a1.jpg",
        ),
        (
            "8584583675698",
            1_796_926_849_762_u64,
            1_u32,
            926_u32,
            1280_u32,
            "https://photo-stal-8.zdn.vn/no/a2.jpg",
        ),
        (
            "8584583676783",
            1_796_926_850_441_u64,
            2_u32,
            926_u32,
            1280_u32,
            "https://photo-stal-27.zdn.vn/no/a3.jpg",
        ),
    ];
    let stored: Vec<StoredMessage> = specs
        .iter()
        .map(|&(gid, cid, idx, w, h, url)| {
            let params = serde_json::json!({
                "groupLayoutId": "1796926849554",
                "isGroupLayout": 1,
                "idInGroup": idx,
                "totalItemInGroup": 3,
                "width": w,
                "height": h,
            })
            .to_string();
            let rec = Sync2MessageRecord {
                sender_id: self_uid.into(),
                client_id: cid,
                msg_status: 0,
                msg_type: 3,
                timestamp: cid,
                global_id: gid.into(),
                content: String::new(),
                meta: Some(Sync2MetaData {
                    attachs: vec![Sync2Attach {
                        params: Some(params),
                        href: Some(url.into()),
                        thumb: Some(url.into()),
                        ..Default::default()
                    }],
                    ..Default::default()
                }),
            };
            sync2_message_to_stored_message(
                &rec,
                &partition,
                self_uid,
                "Đỗ Thành",
                "Đtc",
                &noise_map,
            )
            .expect("convert Sync2 photo record")
        })
        .collect();

    let mut store = MessageStore::open(":memory:").expect("open memory store");
    store
        .upsert_sync_batch(
            &[StoredThread {
                thread_id: thread_id.into(),
                name: "Đtc".into(),
                is_group: false,
                last_ts: 1_796_926_850_441,
                ..Default::default()
            }],
            &stored,
        )
        .expect("upsert sync2 photos");

    let mut hydrated = Thread {
        id: thread_id.into(),
        name: "Đtc".into(),
        ..Default::default()
    };
    store
        .hydrate_single_thread(&mut hydrated, 50)
        .expect("hydrate sync2 photos");

    assert_eq!(hydrated.messages.len(), 3);
    for (idx, msg) in hydrated.messages.iter().enumerate() {
        assert_eq!(
            msg.media_group,
            Some(MediaGroupLayout::new("1796926849554", idx as u32, 3))
        );
    }
    assert_eq!(hydrated.messages[0].media_size, Some([512, 512]));
    assert_eq!(hydrated.messages[1].media_size, Some([926, 1280]));
    assert_eq!(hydrated.messages[2].media_size, Some([926, 1280]));
}

#[test]
fn sparse_sync_upsert_preserves_existing_media_group_and_size() {
    let mut store = MessageStore::open(":memory:").expect("open memory store");
    let thread_id = "3226508141940973766";
    let rich = StoredMessage {
        msg_id: "8584583670959".into(),
        thread_id: thread_id.into(),
        sender_id: "769390114667130285".into(),
        sender_name: "Đỗ Thành".into(),
        text: "[Hình ảnh]".into(),
        msg_type: "chat.photo".into(),
        ts: 1_796_926_851_027,
        is_outgoing: true,
        raw_json: r#"{"cli_msg_id":"1796926849554","link_src":"Hình ảnh Zalo","link_thumb":"https://photo-stal-30.zdn.vn/no/p1.jpg","link_url":"https://photo-stal-30.zdn.vn/no/p1.jpg","media_group":{"id":"1796926849554","index":0,"total":3},"media_size":[512,512]}"#.into(),
    };
    let sparse = StoredMessage {
        raw_json: r#"{"link_src":"Hình ảnh Zalo","link_thumb":"https://photo-stal-30.zdn.vn/no/p1.jpg","link_url":"https://photo-stal-30.zdn.vn/no/p1.jpg"}"#.into(),
        ..rich.clone()
    };
    let thread = StoredThread {
        thread_id: thread_id.into(),
        name: "Đtc".into(),
        is_group: false,
        last_ts: 1_796_926_851_027,
        ..Default::default()
    };
    store
        .upsert_sync_batch(std::slice::from_ref(&thread), &[rich])
        .expect("rich insert");
    store
        .upsert_sync_batch(std::slice::from_ref(&thread), &[sparse])
        .expect("sparse update");

    let mut hydrated = Thread {
        id: thread_id.into(),
        name: "Đtc".into(),
        ..Default::default()
    };
    store
        .hydrate_single_thread(&mut hydrated, 20)
        .expect("hydrate after sparse upsert");

    assert_eq!(hydrated.messages.len(), 1);
    assert_eq!(
        hydrated.messages[0].media_group,
        Some(MediaGroupLayout::new("1796926849554", 0, 3))
    );
    assert_eq!(hydrated.messages[0].media_size, Some([512, 512]));
    assert_eq!(hydrated.messages[0].client_message_id, "1796926849554");
}

#[test]
fn hydrate_still_reconciles_optimistic_out_message_with_server_echo() {
    let mut store = MessageStore::open(":memory:").expect("open memory store");
    let thread_id = "3226508141940973766";
    let thread = StoredThread {
        thread_id: thread_id.into(),
        name: "Đtc".into(),
        is_group: false,
        last_ts: 1_796_926_851_500,
        ..Default::default()
    };
    let server_row = StoredMessage {
        msg_id: "8584583670959".into(),
        thread_id: thread_id.into(),
        sender_id: "769390114667130285".into(),
        sender_name: "Đỗ Thành".into(),
        text: "[Hình ảnh]".into(),
        msg_type: "chat.photo".into(),
        ts: 1_796_926_851_500,
        is_outgoing: true,
        raw_json: r#"{"link_src":"Hình ảnh Zalo","link_url":"https://photo-stal-30.zdn.vn/no/p1.jpg","link_thumb":"https://photo-stal-30.zdn.vn/no/p1.jpg"}"#.into(),
    };
    store
        .upsert_sync_batch(&[thread], &[server_row])
        .expect("insert server row");

    let mut target = Thread {
        id: thread_id.into(),
        name: "Đtc".into(),
        messages: vec![ChatMessage {
            id: "out_1796926851000".into(),
            sender: "Bạn".into(),
            text: "[Hình ảnh]".into(),
            is_outgoing: true,
            ts: 1_796_926_851_000,
            link_url: Some("https://photo-stal-30.zdn.vn/no/p1.jpg".into()),
            ..Default::default()
        }],
        ..Default::default()
    };
    store
        .hydrate_single_thread(&mut target, 20)
        .expect("hydrate onto optimistic out msg");

    assert_eq!(target.messages.len(), 1);
    assert_eq!(target.messages[0].id, "8584583670959");
}

#[test]
fn merge_thread_into_copies_missing_media_group() {
    let mut target = Thread {
        id: "t1".into(),
        name: "Đtc".into(),
        messages: vec![ChatMessage {
            id: "8584583670959".into(),
            text: "[Hình ảnh]".into(),
            is_outgoing: true,
            ts: 1_796_926_851_027,
            link_url: Some("https://photo-stal-30.zdn.vn/no/p1.jpg".into()),
            ..Default::default()
        }],
        ..Default::default()
    };
    let incoming = Thread {
        id: "t1".into(),
        name: "Đtc".into(),
        messages: vec![ChatMessage {
            id: "8584583670959".into(),
            text: "[Hình ảnh]".into(),
            is_outgoing: true,
            ts: 1_796_926_851_027,
            link_url: Some("https://photo-stal-30.zdn.vn/no/p1.jpg".into()),
            media_group: Some(MediaGroupLayout::new("1796926849554", 0, 3)),
            ..Default::default()
        }],
        ..Default::default()
    };
    merge_thread_into(&mut target, incoming, false);
    assert_eq!(
        target.messages[0].media_group,
        Some(MediaGroupLayout::new("1796926849554", 0, 3))
    );
}

#[test]
fn sidebar_sync_tooltip_and_issue_badges_reflect_live_state() {
    let snap = SyncProgressSnapshot {
        sync_id: "s1".into(),
        step: SyncSessionStep::ReceivingBackup,
        total_batches: Some(26),
        received_batches: 23,
        imported_messages: 5,
        mobile_idle: false,
        failure_reason: None,
    };
    let tip = sync_sidebar_tooltip(true, false, 0.31, "", Some(&snap), None);
    assert!(tip.contains("31%"));
    assert!(tip.contains("Gói 23/26"));
    assert!(tip.contains("+5 tin"));

    let err_rep = PhoneSyncReport {
        protocol: PhoneSyncProtocol::CloudOnly,
        failure_reason: Some(SyncFailureReason::ConnectTimeout),
        ..Default::default()
    };
    assert_eq!(sync_report_has_issue(Some(&err_rep)), (true, false));

    let warn_rep = PhoneSyncReport {
        protocol: PhoneSyncProtocol::V2,
        warnings: vec!["one chunk timed out".into()],
        ..Default::default()
    };
    assert_eq!(sync_report_has_issue(Some(&warn_rep)), (false, true));
    assert_eq!(sync_report_has_issue(None), (false, false));
}
