use zalo_rust::endpoints;
use zalo_rust::gui::{
    call_bottom_panel_height, compute_call_incoming_columns, compute_call_top_bar_layout,
};
use zalo_rust::qr::{format_qr_transport_error, qr_auth_candidates};
use zalo_rust::session::Domains;

#[test]
fn call_incoming_columns_never_overlap_across_widths() {
    for vp_w in [520.0_f32, 560.0_f32, 860.0_f32] {
        let max_w = vp_w - 40.0;
        let center_x = vp_w * 0.5;
        for n in [2_usize, 3, 4, 5] {
            let cols = compute_call_incoming_columns(n, center_x, max_w);
            assert_eq!(cols.len(), n);
            assert!(cols[0].0 >= center_x - max_w * 0.5 - 0.5);
            let last = cols[n - 1];
            assert!(last.0 + last.1 <= center_x + max_w * 0.5 + 0.5);
            let span_mid = (cols[0].0 + (last.0 + last.1)) * 0.5;
            assert!((span_mid - center_x).abs() < 0.1);
            for pair in cols.windows(2) {
                let left_circle_right = pair[0].0 + pair[0].1 * 0.5 + 26.0;
                let right_circle_left = pair[1].0 + pair[1].1 * 0.5 - 26.0;
                assert!(
                    right_circle_left - left_circle_right >= 14.0,
                    "vp_w={vp_w} n={n}: circle gap too tight: {}",
                    right_circle_left - left_circle_right
                );
            }
        }
    }
}

#[test]
fn call_top_bar_layout_fits_narrow_and_wide_viewports() {
    for vp_w in [520.0_f32, 560.0_f32, 860.0_f32] {
        let (bar_w, combo_w) = compute_call_top_bar_layout(vp_w, 132.0);
        assert!(bar_w <= vp_w - 32.0 + 0.01);
        assert!(combo_w >= 80.0);
        assert!(combo_w <= 196.0);
    }
}

#[test]
fn call_bottom_panel_heights_leave_margin_for_controls() {
    assert!(call_bottom_panel_height(false, false) >= 166.0);
    assert!(call_bottom_panel_height(false, true) >= 148.0);
    assert!(call_bottom_panel_height(true, false) >= 148.0);
}

#[test]
fn qr_auth_candidates_include_primary_and_chat_fallback_deduped() {
    let domains = Domains::default();
    let list = qr_auth_candidates(&domains);
    assert_eq!(list.first().map(String::as_str), Some(endpoints::AUTH));
    assert!(list.iter().any(|h| h == endpoints::WPA_CHAT));
    let mut uniq = list.clone();
    uniq.sort();
    uniq.dedup();
    assert_eq!(uniq.len(), list.len());
}

#[test]
fn qr_transport_error_redacts_secrets_and_preserves_cause_chain() {
    let root = anyhow::anyhow!("dns error: failed to lookup address");
    let wrapped = root.context(
        "error sending request for url (https://wpa.zaloapp.com/api/login/reqqr?client_time=1796979537&computer_name=NTHUC-H-PC&imei=secret-imei-123&language=vi&signkey=secret-sign-456&type=30)",
    );
    let formatted = format_qr_transport_error(&wrapped);
    assert!(!formatted.contains("secret-imei-123"));
    assert!(!formatted.contains("secret-sign-456"));
    assert!(!formatted.contains("NTHUC-H-PC"));
    assert!(formatted.contains("imei=<redacted>"));
    assert!(formatted.contains("signkey=<redacted>"));
    assert!(formatted.contains("computer_name=<redacted>"));
    assert!(formatted.contains("dns error: failed to lookup address"));
    assert!(formatted.contains("Proxy/VPN"));
}
