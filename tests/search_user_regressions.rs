//! Regressions for `--search-phone` / `--search-oa` lookup helpers.
//! Pure parsing/normalization only: no network, no real `session.json`.

use olaz::chat::{
    is_valid_numeric_thread_id, normalize_oa_id, normalize_phone_for_lookup,
    parse_oa_lookup_profile, profile_is_oa,
};
use serde_json::json;

#[test]
fn normalize_phone_for_lookup_strips_formatting_and_adds_country_code() {
    assert_eq!(normalize_phone_for_lookup("0912 345 678"), "84912345678");
    assert_eq!(normalize_phone_for_lookup("+84 912-345-678"), "84912345678");
    assert_eq!(normalize_phone_for_lookup("84912345678"), "84912345678");
}

#[test]
fn normalize_oa_id_strips_prefix_and_version_suffix() {
    assert_eq!(normalize_oa_id("123456789"), "123456789");
    assert_eq!(normalize_oa_id("  oa_123456789 "), "123456789");
    assert_eq!(normalize_oa_id("OA_123456789"), "123456789");
    assert_eq!(normalize_oa_id("123456789_0"), "123456789");
    assert_eq!(normalize_oa_id("oa_123456789_3"), "123456789");
}

#[test]
fn oa_id_validation_rejects_non_numeric_ids() {
    assert!(is_valid_numeric_thread_id(&normalize_oa_id("oa_123456789")));
    assert!(!is_valid_numeric_thread_id(&normalize_oa_id("oa_abc")));
    assert!(!is_valid_numeric_thread_id(&normalize_oa_id("")));
    assert!(!is_valid_numeric_thread_id(&normalize_oa_id("oa_0")));
}

#[test]
fn parse_oa_lookup_profile_reads_names_avatar_and_oa_marker() {
    let wire = json!({
        "type": 5,
        "displayName": "Acme Store",
        "zaloName": "acme.store",
        "avatar": "https://cdn.example/acme.jpg",
        "status": "Chào bạn"
    });
    let r = parse_oa_lookup_profile("oa_111_0", &wire);
    assert_eq!(r.oa_id, "111");
    assert_eq!(r.display_name, "Acme Store");
    assert_eq!(r.zalo_name, "acme.store");
    assert_eq!(r.avatar, "https://cdn.example/acme.jpg");
    assert_eq!(r.status, "Chào bạn");
    assert_eq!(r.is_oa, Some(true));
}

#[test]
fn parse_oa_lookup_profile_falls_back_to_oa_info_and_id() {
    let wire = json!({ "type": 0, "oaInfo": { "name": "Nested OA" } });
    let r = parse_oa_lookup_profile("222", &wire);
    assert_eq!(r.display_name, "Nested OA");
    // `type: 0` is a regular user even if an (empty-ish) oaInfo object is present.
    assert_eq!(r.is_oa, profile_is_oa(&wire));

    let bare = parse_oa_lookup_profile("oa_333", &json!({ "type": 1 }));
    assert_eq!(bare.display_name, "333");
    assert_eq!(bare.zalo_name, "333");
    assert_eq!(bare.is_oa, Some(true));
}
