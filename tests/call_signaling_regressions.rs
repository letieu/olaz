use serde_json::json;
use zalo_rust::call::{build_requestcall_401_body, format_call_init_error};
use zalo_rust::endpoints;
use zalo_rust::session::{redact_urls_in_text, Domains};

#[test]
fn requestcall_401_preserves_video_type_request() {
    let body = build_requestcall_401_body(
        &json!({
            "calleeId": "123456",
            "callId": 42,
            "codec": "[]",
            "typeRequest": 3
        }),
        "test-imei",
    );
    assert_eq!(body["typeRequest"], json!(3));
    assert_eq!(body["calleeId"], json!("123456"));
    assert_eq!(body["imei"], json!("test-imei"));
}

#[test]
fn requestcall_401_supports_legacy_type_key_and_default_voice() {
    let legacy = build_requestcall_401_body(&json!({ "calleeId": "123", "type": 3 }), "imei-a");
    assert_eq!(legacy["typeRequest"], json!(3));

    let fallback = build_requestcall_401_body(&json!({ "calleeId": "123" }), "imei-b");
    assert_eq!(fallback["typeRequest"], json!(1));
}

#[test]
fn requestcall_401_media_path_keeps_exact_seven_keys() {
    let body = build_requestcall_401_body(
        &json!({
            "callId": 99,
            "calleeId": "123",
            "codec": "[]",
            "extendData": "{\"callType\":1}",
            "rtpAddress": "1.2.3.4:4200",
            "rtcpAddress": "1.2.3.4:4200",
            "session": "sess",
            "typeRequest": 3
        }),
        "ignored-imei",
    );
    let obj = body.as_object().expect("401 body must be object");
    assert_eq!(obj.len(), 7);
    assert!(obj.get("typeRequest").is_none());
    assert!(obj.get("imei").is_none());
}

#[test]
fn voice_call_candidates_include_primary_and_fallback_trusted_hosts() {
    let domains = Domains::default();
    let list = domains.candidates("voice_call");
    assert_eq!(
        list.first().map(String::as_str),
        Some(endpoints::VOICE_CALL)
    );
    assert!(
        list.iter().any(|h| h == endpoints::VOICE_CALL_FALLBACK),
        "voice_call candidates missing fallback host: {list:?}"
    );
    assert!(list
        .iter()
        .all(|h| endpoints::is_trusted_zalo_cookie_host(h)));
}

#[test]
fn format_call_init_error_redacts_encrypted_params_and_summarizes_transport() {
    let raw_err = anyhow::anyhow!(
        "error sending request for url (https://voicecall-wpa.chat.zalo.me/api/voicecall/requestcall?zpw_ver=697&zpw_type=30&params=SECRET_ENCRYPTED_BLOB%3D)"
    );
    let msg = format_call_init_error(&raw_err);
    assert!(
        !msg.contains("SECRET_ENCRYPTED_BLOB"),
        "params leaked: {msg}"
    );
    assert!(
        msg.contains("params=<redacted>"),
        "missing redaction marker: {msg}"
    );
    assert!(
        msg.contains("Không thể kết nối máy chủ cuộc gọi"),
        "expected user-friendly Vietnamese summary: {msg}"
    );

    let redacted = redact_urls_in_text(
        "upstream failed at https://voicecall-wpa.chat.zalo.me/api/voicecall/requestcall?zpw_ver=697&params=ABC123&zpw_sek=ZZZ next step",
    );
    assert!(!redacted.contains("ABC123"));
    assert!(!redacted.contains("ZZZ"));
    assert!(redacted.contains("params=<redacted>"));
    assert!(redacted.contains("zpw_sek=<redacted>"));
}
