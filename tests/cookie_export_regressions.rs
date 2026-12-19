use olaz::session::{
    export_zca_cookie, zca_cookie_from_saved, Domains, LoginInfo, SavedSession, APP_USER_AGENT,
};

fn saved_session() -> SavedSession {
    SavedSession {
        imei: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef01234".to_string(),
        computer_name: "TEST".to_string(),
        secret_key_b64: None,
        session_key: None,
        zpw_sek: Some("sek-fixture".to_string()),
        login: Some(LoginInfo {
            uin: "1000000000000000001".to_string(),
            zpw_enk: "enk-fixture".to_string(),
            zpw_sek: "sek-fixture".to_string(),
            display_name: "Fixture".to_string(),
            send2me_id: "0".to_string(),
            avatar: String::new(),
            phone: String::new(),
        }),
        domains: Domains::default(),
        expired_at: None,
        proxy_url: None,
    }
}

#[test]
fn zca_cookie_document_has_expected_shape() {
    let doc = zca_cookie_from_saved(&saved_session()).unwrap();
    assert_eq!(doc.user_agent, APP_USER_AGENT);
    assert_eq!(doc.language, "vi");
    assert_eq!(doc.imei, saved_session().imei);
    assert_eq!(doc.cookie.len(), 2);
    assert_eq!(doc.cookie[0].key, "zpw_sek");
    assert_eq!(doc.cookie[0].value, "sek-fixture");
    assert_eq!(doc.cookie[1].key, "zpw_enk");
    assert_eq!(doc.cookie[1].value, "enk-fixture");
    for entry in &doc.cookie {
        assert_eq!(entry.domain, "chat.zalo.me");
        assert_eq!(entry.path, "/");
        assert!(entry.secure);
        assert!(entry.http_only);
    }
}

#[test]
fn export_writes_zca_cookie_json_from_plaintext_session() {
    let dir = tempfile::tempdir().unwrap();
    let session_path = dir.path().join("session.json");
    let out_path = dir.path().join("cookie.json");
    std::fs::write(
        &session_path,
        serde_json::to_vec(&saved_session()).unwrap(),
    )
    .unwrap();
    export_zca_cookie(&session_path, &out_path).unwrap();
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&out_path).unwrap()).unwrap();
    assert_eq!(value["imei"], saved_session().imei);
    assert_eq!(value["userAgent"], APP_USER_AGENT);
    assert_eq!(value["language"], "vi");
    assert_eq!(value["cookie"][0]["key"], "zpw_sek");
    assert_eq!(value["cookie"][0]["httpOnly"], true);
    assert_eq!(value["cookie"][1]["key"], "zpw_enk");
    assert_eq!(value["cookie"][1]["secure"], true);
}

#[test]
fn zca_cookie_requires_session_tokens() {
    let mut saved = saved_session();
    saved.login = None;
    assert!(zca_cookie_from_saved(&saved).is_err());
}
