use olaz::gui::RgbaImage;
use olaz::gui::{
    blur_qr_color_image, compute_login_layout, format_qr_error_summary, format_qr_remaining,
};

#[test]
fn desktop_widths_use_two_column_split_within_bounds() {
    for (avail_w, avail_h) in [(1020.0_f32, 700.0_f32), (880.0, 620.0), (740.0, 520.0)] {
        let m = compute_login_layout(avail_w, avail_h);
        assert!(m.two_column, "expected 2-column layout at {avail_w}x{avail_h}");
        assert!(
            m.shell_w <= avail_w,
            "shell_w ({}) exceeded avail_w ({avail_w})",
            m.shell_w
        );
        assert!(
            (m.left_w + m.right_w + 1.0 - m.shell_w).abs() < 0.01,
            "column widths ({} + {} + 1.0) did not sum to shell_w ({})",
            m.left_w,
            m.right_w,
            m.shell_w
        );
        assert!(
            m.qr_img_side >= 152.0 && m.qr_box_side <= m.right_w,
            "unexpected QR geometry ({}/{}) inside right_w ({})",
            m.qr_img_side,
            m.qr_box_side,
            m.right_w
        );
        assert!(m.top_pad >= 18.0, "expected top_pad >= 18.0, got {}", m.top_pad);
    }
}

#[test]
fn narrow_widths_collapse_to_single_column_without_overflow() {
    for (avail_w, avail_h) in [(739.0_f32, 600.0_f32), (480.0, 360.0), (320.0, 240.0)] {
        let m = compute_login_layout(avail_w, avail_h);
        assert!(!m.two_column, "expected 1-column layout at {avail_w}x{avail_h}");
        assert!(
            m.shell_w <= avail_w,
            "shell_w ({}) overflowed avail_w ({avail_w})",
            m.shell_w
        );
        assert!(
            m.qr_box_side < m.shell_w,
            "qr_box_side ({}) should fit inside shell_w ({})",
            m.qr_box_side,
            m.shell_w
        );
        assert!(
            m.qr_img_side > 0.0 && m.qr_img_side < m.qr_box_side,
            "qr_img_side ({}) should be positive and fit inside qr_box_side ({})",
            m.qr_img_side,
            m.qr_box_side
        );
    }
}

#[test]
fn non_finite_or_zero_viewports_do_not_panic() {
    for (avail_w, avail_h) in [
        (0.0_f32, 0.0_f32),
        (-100.0, -50.0),
        (f32::NAN, f32::INFINITY),
    ] {
        let m = compute_login_layout(avail_w, avail_h);
        assert!(!m.two_column);
        assert!(m.shell_w.is_finite() && m.shell_w > 0.0);
        assert!(m.left_w.is_finite() && m.left_w > 0.0);
        assert!(m.right_w.is_finite() && m.right_w > 0.0);
        assert!(m.qr_box_side.is_finite() && m.qr_box_side > 0.0);
        assert!(m.qr_img_side.is_finite() && m.qr_img_side > 0.0);
        assert!(m.top_pad.is_finite() && m.top_pad > 0.0);
    }
}

#[test]
fn blur_qr_color_image_reduces_module_contrast_and_preserves_size() {
    let w = 45usize;
    let mut pixels = Vec::with_capacity(w * w);
    for y in 0..w {
        for x in 0..w {
            let dark = ((x + y) & 1) == 0;
            pixels.extend_from_slice(if dark { &[15, 23, 42, 255] } else { &[255, 255, 255, 255] });
        }
    }
    let src = RgbaImage {
        width: w as u32,
        height: w as u32,
        pixels,
    };
    let blurred = blur_qr_color_image(&src);
    assert_eq!([blurred.width, blurred.height], [w as u32, w as u32]);
    assert_eq!(blurred.pixels.len(), w * w * 4);

    let mut min_r = u8::MAX;
    let mut max_r = 0u8;
    for y in 6..(w - 6) {
        for x in 6..(w - 6) {
            let r = blurred.pixels[(y * w + x) * 4];
            min_r = min_r.min(r);
            max_r = max_r.max(r);
        }
    }
    let spread = max_r.saturating_sub(min_r);
    assert!(
        spread < 90,
        "expected blurred QR inner contrast spread < 90 (got {spread}, min={min_r}, max={max_r})"
    );

    let empty = blur_qr_color_image(&RgbaImage::default());
    assert_eq!([empty.width, empty.height], [0, 0]);

    let tiny = RgbaImage {
        width: 1,
        height: 1,
        pixels: vec![0, 0, 0, 255],
    };
    let blurred_tiny = blur_qr_color_image(&tiny);
    assert_eq!([blurred_tiny.width, blurred_tiny.height], [1, 1]);
}

#[test]
fn format_qr_error_summary_strips_boilerplate_and_classifies_causes() {
    let (title, sub, detail) = format_qr_error_summary(
        "⚠️ Quét QR thất bại hoặc hết hạn: hết thời gian chờ quét QR (180s)",
    );
    assert_eq!(title, "Mã QR đã hết hạn");
    assert_eq!(sub, "Tải mã mới để tiếp tục quét");
    assert!(!detail.contains("⚠️"));
    assert!(!detail.contains("Quét QR thất bại hoặc hết hạn:"));
    assert!(detail.starts_with("Hết thời gian"));

    let (title, _, _) = format_qr_error_summary(
        "Zalo đang giới hạn tạo mã QR — vui lòng đợi 60 giây rồi thử lại (18012)",
    );
    assert_eq!(title, "Tạm giới hạn tạo mã");

    let (title, _, _) = format_qr_error_summary("Lỗi kết nối máy chủ");
    assert_eq!(title, "Không thể quét mã QR");
}

#[test]
fn format_qr_remaining_formats_mm_ss() {
    assert_eq!(format_qr_remaining(180), "03:00");
    assert_eq!(format_qr_remaining(65), "01:05");
    assert_eq!(format_qr_remaining(9), "00:09");
    assert_eq!(format_qr_remaining(0), "00:00");
}
