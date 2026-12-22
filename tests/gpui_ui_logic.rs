use olaz::chat::{ChatMessage, CLEAR_REACTION_CODE};
use olaz::gui::gpui_ui::{
    attachment_file_request, canonical_theme_id, chat_notification_banner, copy_flash_strength, emoji_completions, emoji_token_prefix,
    fresh_unread_ids, highlight_ranges, message_has_user_reaction, message_is_blank,
    message_text_matches, message_user_reaction, nearest_visible_message, palette_match_score,
    preferred_mono_font, char_range_to_bytes, clamp_char_offset, phone_sync_progress_label, reaction_emoji_for_key,
    reaction_code_for_prompt_key, reaction_prompt_default_index, reaction_toggle_code,
    sender_prompt, set_later_thread, smooth_caret_spring, step_index, thread_display_name, tree_section_index,
    step_char_cursor, visual_message_char_range, visual_order, visual_range, word_step,
    visual_selection_text,
    REACTION_CHOICES,
};
use olaz::reactions::ReactionSummary;

fn reacted_message(emoji: &str, reactor_ids: &[&str]) -> ChatMessage {
    ChatMessage {
        reaction_summaries: vec![ReactionSummary {
            emoji: emoji.to_string(),
            count: reactor_ids.len() as u64,
            reactor_ids: reactor_ids.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn smooth_caret_spring_is_critically_damped_and_snappy() {
    let (stiffness, damping, mass) = smooth_caret_spring();
    let omega = (stiffness / mass).sqrt();
    let zeta = damping / (2.0 * (stiffness * mass).sqrt());
    assert!((zeta - 1.0).abs() < 1e-6, "critically damped: no overshoot");
    let err = |t: f32| 60.0 * (1.0 + omega * t) * (-omega * t).exp();
    assert!(err(0.1) < 3.0, "caret >=95% caught up on a 60px jump within 100ms");
    assert!(err(0.25) < 0.05, "caret settled within 250ms");
}

#[test]
fn palette_matches_vietnamese_without_accents() {
    let score = palette_match_score("Trả lời tin nhắn", "tra loi");
    assert!(score.is_some(), "accent-folded query should match");
    assert!(palette_match_score("Trả lời tin nhắn", "tl").is_some());
    assert!(palette_match_score("Zalo", "xyz").is_none());
}

#[test]
fn palette_prefers_earlier_contiguous_match() {
    let early = palette_match_score("abc def", "abc").unwrap_or(0);
    let late = palette_match_score("def abc", "abc").unwrap_or(0);
    assert!(early > late);
}

#[test]
fn message_cursor_steps_stay_inside_rendered_window() {
    assert_eq!(step_index(0, 1, 0, 3), Some(1));
    assert_eq!(step_index(2, 1, 0, 3), None);
    assert_eq!(step_index(0, -1, 0, 3), None);
    assert_eq!(step_index(5, -2, 3, 10), Some(3));
    assert_eq!(step_index(5, -2, 4, 10), None);
    assert_eq!(step_index(0, 1, 0, 0), None);
    assert_eq!(step_index(0, 1, 5, 5), None);
}

#[test]
fn emoji_shortcode_completion_reads_the_trailing_token() {
    assert_eq!(emoji_token_prefix("on it :shi"), Some("shi".to_string()));
    assert_eq!(emoji_token_prefix(":shi"), Some("shi".to_string()));
    assert_eq!(emoji_token_prefix("no shortcode here"), None);
    assert_eq!(emoji_token_prefix(":ship:"), None);
    assert_eq!(emoji_completions("shi").len(), 2);
    assert_eq!(emoji_completions("ship")[0].0, "ship");
    assert!(emoji_completions("zzzz").is_empty());
}

#[test]
fn conversation_search_matches_accent_folded_substrings() {
    assert!(message_text_matches("Trả lời tin nhắn", "tra loi"));
    assert!(message_text_matches(
        "Payments still double-charge",
        "charge"
    ));
    assert!(!message_text_matches("Payments", "xyz"));
    assert!(!message_text_matches("anything", "   "));
}

#[test]
fn highlight_ranges_map_accent_folded_matches_to_original_bytes() {
    let text = "Trả lời tin nhắn";
    let ranges = highlight_ranges(text, "tra loi");
    assert_eq!(ranges.len(), 1);
    assert_eq!(&text[ranges[0].clone()], "Trả lời");

    let text = "pay payments pay";
    let ranges = highlight_ranges(text, "pay");
    assert_eq!(ranges.len(), 3);
    for range in ranges {
        assert_eq!(&text[range], "pay");
    }

    assert!(highlight_ranges("nothing here", "xyz").is_empty());
    assert!(highlight_ranges("anything", "  ").is_empty());
}

#[test]
fn phone_sync_status_labels_guide_the_user() {
    assert_eq!(
        phone_sync_progress_label("hãy mở Zalo và bấm Đồng bộ ngay", 0.1),
        "Waiting for approval on your phone…"
    );
    assert_eq!(
        phone_sync_progress_label("Đang nhận gói tin", 0.5),
        "Receiving messages from phone… 50%"
    );
    assert_eq!(
        phone_sync_progress_label("khác", 0.25),
        "Syncing from phone… 25%"
    );
}

#[test]
fn viewport_motions_pick_nearest_visible_message() {
    let map = [None, Some(5), None, Some(6), Some(7)];
    assert_eq!(nearest_visible_message(&map, 0, false), Some(5));
    assert_eq!(nearest_visible_message(&map, 4, true), Some(7));
    assert_eq!(nearest_visible_message(&map, 4, false), Some(7));
    assert_eq!(nearest_visible_message(&map, 2, true), Some(5));
    assert_eq!(nearest_visible_message(&map, 2, false), Some(6));
    assert_eq!(nearest_visible_message(&map, 99, true), Some(7));
    assert_eq!(nearest_visible_message(&[None, None], 0, false), None);
    assert_eq!(nearest_visible_message(&[], 0, false), None);
}

#[test]
fn fresh_unread_ids_detect_new_incoming_messages() {
    use std::collections::HashSet;
    use olaz::chat::ChatMessage;

    let mut incoming = ChatMessage::default();
    incoming.id = "1001".into();
    incoming.ts = 100;
    let mut outgoing = ChatMessage::default();
    outgoing.id = "1002".into();
    outgoing.ts = 101;
    outgoing.is_outgoing = true;
    let mut old = ChatMessage::default();
    old.id = "1000".into();
    old.ts = 90;
    let messages = vec![old.clone(), incoming.clone(), outgoing];
    let old_ids: HashSet<String> = [old.id.clone()].into_iter().collect();
    assert_eq!(
        fresh_unread_ids(&messages, "", &old_ids, 90, false),
        vec!["1001".to_string()]
    );
    assert_eq!(
        fresh_unread_ids(&messages, "1000", &HashSet::new(), 0, false),
        vec!["1001".to_string()]
    );
    assert!(fresh_unread_ids(&messages, "", &HashSet::new(), 0, false).is_empty());
    assert_eq!(fresh_unread_ids(&messages, "", &old_ids, 90, true).len(), 1);
    // Seen cursor wins over was_empty (startup summaries have no loaded
    // messages): history at/below the cursor is not fresh, even when the
    // caller knows no message ids yet.
    assert_eq!(
        fresh_unread_ids(&messages, "1001", &HashSet::new(), 0, true),
        Vec::<String>::new()
    );
    assert_eq!(
        fresh_unread_ids(&messages, "1000", &HashSet::new(), 0, true),
        vec!["1001".to_string()]
    );
    // was_empty with a known max ts only the truly newer messages count.
    assert_eq!(
        fresh_unread_ids(&messages, "", &HashSet::new(), 95, true),
        vec!["1001".to_string()]
    );
}

#[test]
fn unread_mark_payload_matches_zalo_web_shape() {
    use olaz::chat::build_unread_mark_payload;

    let add_user = build_unread_mark_payload("u12345", false, true, "777", "12345", 1_700_000_000_000);
    assert_eq!(add_user["convsGroup"], serde_json::json!([]));
    assert_eq!(add_user["convsUser"][0]["id"], "12345");
    assert_eq!(add_user["convsUser"][0]["cliMsgId"], "777");
    assert_eq!(add_user["convsUser"][0]["fromUid"], "12345");
    assert_eq!(add_user["convsUser"][0]["ts"], 1_700_000_000_000i64);

    let add_group = build_unread_mark_payload("group_999", true, true, "", "", 1);
    assert_eq!(add_group["convsGroup"][0]["id"], "999");
    assert_eq!(add_group["convsGroup"][0]["cliMsgId"], "-1");
    assert_eq!(add_group["convsGroup"][0]["fromUid"], "-1");

    let remove_user = build_unread_mark_payload("oneone_12345", false, false, "", "", 42);
    assert_eq!(remove_user["convsUser"], serde_json::json!(["12345"]));
    assert_eq!(remove_user["convsUserData"], serde_json::json!([{"id": "12345", "ts": 42}]));
    assert_eq!(remove_user["convsGroupData"], serde_json::json!([]));

    let remove_group = build_unread_mark_payload("g999", true, false, "", "", 43);
    assert_eq!(remove_group["convsGroup"], serde_json::json!(["999"]));
    assert_eq!(remove_group["convsGroupData"], serde_json::json!([{"id": "999", "ts": 43}]));
}

#[test]
fn later_queue_is_local_canonical_and_deduplicated() {
    let mut ids = Vec::new();
    set_later_thread(&mut ids, "u12345", false, true);
    set_later_thread(&mut ids, "12345", false, true);
    assert_eq!(ids, vec!["12345".to_string()]);
    set_later_thread(&mut ids, "g_999", true, true);
    set_later_thread(&mut ids, "group_999", true, true);
    assert_eq!(ids, vec!["12345".to_string(), "g999".to_string()]);
    set_later_thread(&mut ids, "oneone_12345", false, false);
    assert_eq!(ids, vec!["g999".to_string()]);
    set_later_thread(&mut ids, "g999", true, false);
    assert!(ids.is_empty());
}

#[test]
fn sidebar_tree_buckets_use_unread_pin_later_rest_precedence() {
    assert_eq!(tree_section_index(true, true, true), 0);
    assert_eq!(tree_section_index(false, true, true), 1);
    assert_eq!(tree_section_index(false, false, true), 2);
    assert_eq!(tree_section_index(false, false, false), 3);
}

#[test]
fn thread_display_name_prefixes_groups_only() {
    assert_eq!(thread_display_name(false, "Alice"), "Alice");
    assert_eq!(thread_display_name(true, "Team"), "# Team");
}

#[test]
fn sender_prompt_marks_outgoing_and_incoming() {
    assert_eq!(sender_prompt(true, "You"), "You");
    assert_eq!(sender_prompt(false, "Alice"), "Alice");
    assert_eq!(sender_prompt(false, " "), "?");
}

#[test]
fn attachment_file_request_returns_downloadable_files_only() {
    let file = ChatMessage {
        kind: olaz::message_model::MessageKind::File,
        text: "[Tập tin] report.xml".into(),
        link_url: Some("https://cdn.example.com/renewMedia?file=1".into()),
        link_title: Some("report.xml".into()),
        ..Default::default()
    };
    assert_eq!(
        attachment_file_request(&file),
        Some((
            "https://cdn.example.com/renewMedia?file=1".into(),
            "report.xml".into()
        ))
    );
    let image = ChatMessage {
        kind: olaz::message_model::MessageKind::File,
        text: "[Tập tin] photo.png".into(),
        link_url: Some("https://cdn.example.com/renewMedia?file=2".into()),
        link_title: Some("photo.png".into()),
        ..Default::default()
    };
    assert_eq!(attachment_file_request(&image), None);
}

mod vim_logic {
    use olaz::gui::gpui_ui::vim::{RegisterKind, VimEffect, VimInput, VimKey, VimMode};

    struct Buffer {
        text: String,
        cursor: usize,
        vim: VimInput,
    }

    impl Buffer {
        fn new(text: &str, cursor: usize) -> Self {
            let mut vim = VimInput::new();
            let cursor = vim.enter_normal(text, cursor);
            Self {
                text: text.to_string(),
                cursor,
                vim,
            }
        }

        fn key(&mut self, key: VimKey) {
            let effect = self.vim.feed(&self.text, self.cursor, key);
            self.apply(effect);
        }

        fn keys(&mut self, keys: &str) {
            for ch in keys.chars() {
                self.key(VimKey::Char(ch));
            }
        }

        fn apply(&mut self, effect: VimEffect) {
            match effect {
                VimEffect::None | VimEffect::Undo | VimEffect::Redo => {}
                VimEffect::Move { cursor, .. } => self.cursor = cursor,
                VimEffect::Edit { range, text, cursor } => {
                    let start = range.start.min(self.text.len());
                    let end = range.end.min(self.text.len()).max(start);
                    let mut next = String::new();
                    next.push_str(&self.text[..start]);
                    next.push_str(&text);
                    next.push_str(&self.text[end..]);
                    self.text = next;
                    self.cursor = cursor;
                }
            }
        }
    }

    #[test]
    fn vim_words_operators_counts_and_change() {
        let mut buf = Buffer::new("hello world", 0);
        buf.keys("dw");
        assert_eq!(buf.text, "world");
        assert_eq!(buf.vim.register(), ("hello ", RegisterKind::Char));

        let mut buf = Buffer::new("foo bar baz", 0);
        buf.keys("2dw");
        assert_eq!(buf.text, "baz");
        assert!(!buf.vim.has_pending());

        let mut buf = Buffer::new("foo bar", 0);
        buf.keys("cw");
        assert_eq!(buf.text, " bar");
        assert_eq!(buf.vim.mode(), VimMode::Insert);
    }

    #[test]
    fn vim_linewise_delete_yank_paste_and_moves() {
        let mut buf = Buffer::new("alpha\nbeta\ngamma", 6);
        buf.keys("dd");
        assert_eq!(buf.text, "alpha\ngamma");
        assert_eq!(buf.vim.register(), ("beta", RegisterKind::Line));

        let mut buf = Buffer::new("one\ntwo", 0);
        buf.keys("yyp");
        assert_eq!(buf.text, "one\none\ntwo");
        assert_eq!(buf.cursor, 4);

        let mut buf = Buffer::new("ab\ncd\nef", 0);
        buf.keys("G");
        assert_eq!(buf.cursor, 6);
        buf.keys("gg");
        assert_eq!(buf.cursor, 0);
        buf.keys("jl");
        assert_eq!(buf.cursor, 4);
        buf.keys("k");
        assert_eq!(buf.cursor, 1);
    }

    #[test]
    fn vim_visual_selection_and_paste() {
        let mut buf = Buffer::new("abc def", 0);
        buf.keys("vll");
        assert_eq!(buf.vim.mode(), VimMode::Visual);
        buf.keys("d");
        assert_eq!(buf.text, " def");
        assert_eq!(buf.vim.register(), ("abc", RegisterKind::Char));
        buf.keys("p");
        assert_eq!(buf.text, " abcdef");
        assert_eq!(buf.vim.mode(), VimMode::Normal);
    }

    #[test]
    fn vim_text_objects_and_replace() {
        let mut buf = Buffer::new("hello world", 2);
        buf.keys("ciw");
        assert_eq!(buf.text, " world");
        assert_eq!(buf.vim.mode(), VimMode::Insert);

        let mut buf = Buffer::new("say \"hi\" now", 6);
        buf.keys("ci\"");
        assert_eq!(buf.text, "say \"\" now");
        assert_eq!(buf.vim.mode(), VimMode::Insert);

        let mut buf = Buffer::new("f(a,b)", 3);
        buf.keys("di(");
        assert_eq!(buf.text, "f()");

        let mut buf = Buffer::new("abc", 1);
        buf.keys("rX");
        assert_eq!(buf.text, "aXc");
        buf.keys("~");
        assert_eq!(buf.text, "axc");
    }

    #[test]
    fn vim_escape_cancels_pending_and_leaves_visual() {
        let mut buf = Buffer::new("abc", 0);
        buf.keys("d");
        assert!(buf.vim.has_pending());
        buf.key(VimKey::Esc);
        assert!(!buf.vim.has_pending());
        buf.keys("x");
        assert_eq!(buf.text, "bc");

        let mut buf = Buffer::new("abc", 1);
        buf.keys("v");
        assert_eq!(buf.vim.mode(), VimMode::Visual);
        buf.key(VimKey::Esc);
        assert_eq!(buf.vim.mode(), VimMode::Normal);
        assert_eq!(buf.cursor, 1);
    }

    #[test]
    fn vim_find_backward_and_word_motions_match_vim() {
        let mut buf = Buffer::new("foo.bar abc", 0);
        buf.keys("dt.");
        assert_eq!(buf.text, ".bar abc");

        let mut buf = Buffer::new("foo.bar abc", 0);
        buf.keys("df.");
        assert_eq!(buf.text, "bar abc");

        let mut buf = Buffer::new("abcde", 4);
        buf.keys("dFb");
        assert_eq!(buf.text, "ae");

        let mut buf = Buffer::new("abcdef", 5);
        buf.keys("dTc");
        assert_eq!(buf.text, "abcf");

        let mut buf = Buffer::new("hello world", 6);
        buf.keys("db");
        assert_eq!(buf.text, "world");

        let mut buf = Buffer::new("hello world", 0);
        buf.keys("w");
        assert_eq!(buf.cursor, 6);
        buf.keys("b");
        assert_eq!(buf.cursor, 0);
        buf.keys("e");
        assert_eq!(buf.cursor, 4);
    }

    #[test]
    fn vim_edits_multibyte_vietnamese_text() {
        let mut buf = Buffer::new("Trả lời", 2);
        buf.keys("diw");
        assert_eq!(buf.text, " lời");

        let mut buf = Buffer::new("Trả lời", 0);
        buf.keys("dw");
        assert_eq!(buf.text, "lời");
    }
}

#[test]
fn blank_placeholder_messages_are_filtered() {
    use olaz::chat::ChatMessage;

    let empty = ChatMessage {
        id: "1".into(),
        sender: "Tôi".into(),
        ..Default::default()
    };
    assert!(message_is_blank(&empty));

    let text = ChatMessage {
        text: "hello".into(),
        ..Default::default()
    };
    assert!(!message_is_blank(&text));

    let sticker = ChatMessage {
        sticker_id: Some(1),
        ..Default::default()
    };
    assert!(!message_is_blank(&sticker));

    let reply = ChatMessage {
        reply_to_text: Some("quoted".into()),
        ..Default::default()
    };
    assert!(!message_is_blank(&reply));
}


#[test]
fn reaction_prompt_keys_map_to_choices_in_order() {
    assert_eq!(REACTION_CHOICES, ["👍", "❤️", "😆", "😮", "😢", "😠"]);
    for (index, emoji) in REACTION_CHOICES.iter().enumerate() {
        let key = (index + 1).to_string();
        assert_eq!(reaction_emoji_for_key(&key), Some(*emoji));
    }
    assert_eq!(reaction_emoji_for_key("0"), None);
    assert_eq!(reaction_emoji_for_key("7"), None);
    assert_eq!(reaction_emoji_for_key("x"), None);
}

#[test]
fn like_toggles_off_only_when_my_thumb_is_present() {
    let mine = reacted_message("👍", &["42", "7"]);
    assert!(message_has_user_reaction(&mine, "42", "👍"));
    assert_eq!(reaction_toggle_code(&mine, "42", "👍"), CLEAR_REACTION_CODE);
    // Someone else's like, or my different emoji, does not toggle off.
    let theirs = reacted_message("👍", &["7"]);
    assert!(!message_has_user_reaction(&theirs, "42", "👍"));
    assert_eq!(reaction_toggle_code(&theirs, "42", "👍"), "👍");
    let my_heart = reacted_message("❤️", &["42"]);
    assert_eq!(reaction_toggle_code(&my_heart, "42", "👍"), "👍");
    assert_eq!(reaction_toggle_code(&my_heart, "42", "❤️"), CLEAR_REACTION_CODE);
}

#[test]
fn user_reaction_lookup_finds_my_emoji_for_remove_key() {
    let msg = reacted_message("😆", &["9", "42"]);
    assert_eq!(message_user_reaction(&msg, "42"), Some("😆".to_string()));
    assert_eq!(message_user_reaction(&msg, "7"), None);
    assert_eq!(message_user_reaction(&ChatMessage::default(), "42"), None);
    assert_eq!(message_user_reaction(&msg, ""), None);
}

#[test]
fn reaction_prompt_preselects_my_reaction_else_like() {
    // No reaction of mine: 👍 preselected, so `R` then `↵` is a quick like toggle.
    assert_eq!(reaction_prompt_default_index(&ChatMessage::default(), "42"), 0);
    assert_eq!(
        reaction_prompt_default_index(&reacted_message("👍", &["7"]), "42"),
        0
    );
    // My existing reaction is preselected (↵ toggles it off).
    assert_eq!(
        reaction_prompt_default_index(&reacted_message("😆", &["42"]), "42"),
        2
    );
    // A reaction outside the prompt choices falls back to 👍.
    assert_eq!(
        reaction_prompt_default_index(&reacted_message("🔥", &["42"]), "42"),
        0
    );
    // Prompt navigation clamps at the remove chip (index 6), never past it.
    assert_eq!(step_index(6, 1, 0, 7), None);
    assert_eq!(step_index(0, -1, 0, 7), None);
    assert_eq!(step_index(5, 1, 0, 7), Some(6));
}

#[test]
fn remove_key_always_clears_even_without_reactor_ids() {
    // Server summaries often arrive as counts with no reactor list;
    // gating `0` on detecting my reaction made it silently do nothing.
    let count_only = ChatMessage {
        reaction_summaries: vec![ReactionSummary {
            emoji: "👍".into(),
            count: 3,
            ..Default::default()
        }],
        ..Default::default()
    };
    assert_eq!(
        reaction_code_for_prompt_key(&count_only, "42", "0"),
        Some(CLEAR_REACTION_CODE)
    );
    assert_eq!(
        reaction_code_for_prompt_key(&ChatMessage::default(), "42", "0"),
        Some(CLEAR_REACTION_CODE)
    );
    // Digit toggles still work, and unknown keys map to nothing.
    assert_eq!(reaction_code_for_prompt_key(&count_only, "42", "2"), Some("❤️"));
    assert_eq!(
        reaction_code_for_prompt_key(&reacted_message("👍", &["42"]), "42", "1"),
        Some(CLEAR_REACTION_CODE)
    );
    assert_eq!(reaction_code_for_prompt_key(&count_only, "42", "x"), None);
}

#[test]
fn notification_banner_compacts_and_counts() {
    assert_eq!(
        chat_notification_banner("  Alice\nBob ", "hello   world", 1),
        ("Alice Bob".to_string(), "hello world".to_string())
    );
    assert_eq!(
        chat_notification_banner("Alice", "", 3),
        ("Alice".to_string(), "3 new messages".to_string())
    );
    assert_eq!(
        chat_notification_banner("", "hi", 1),
        ("Olaz".to_string(), "hi".to_string())
    );
    let (_, body) = chat_notification_banner("A", &"x".repeat(200), 2);
    assert!(body.starts_with("2 new messages: "));
    assert!(body.ends_with('…'));
    assert!(body.chars().count() <= 140);
}

#[test]
fn visual_selection_copies_inclusive_range_in_order() {
    assert_eq!(visual_range(2, 5), (2, 5));
    assert_eq!(visual_range(5, 2), (2, 5));
    assert_eq!(visual_range(3, 3), (3, 3));
    let msg = |id: &str, text: &str| ChatMessage {
        id: id.to_string(),
        text: text.to_string(),
        ..Default::default()
    };
    let msgs = vec![
        msg("1", "one"),
        msg("2", "  "),
        msg("sys_3", "system notice"),
        msg("4", "four\n"),
        msg("5", "five"),
    ];
    // Whole-message selection (linewise, or offsets clamped to the edges).
    assert_eq!(
        visual_selection_text(&msgs, (0, 0), (4, usize::MAX), true),
        ("one\n\nfour\n\nfive".to_string(), 3)
    );
    assert_eq!(
        visual_selection_text(&msgs, (0, 0), (4, usize::MAX), false),
        ("one\n\nfour\n\nfive".to_string(), 3)
    );
    assert_eq!(
        visual_selection_text(&msgs, (4, 0), (4, usize::MAX), false),
        ("five".to_string(), 1)
    );
    assert_eq!(
        visual_selection_text(&msgs, (0, 0), (99, 0), false),
        (String::new(), 0)
    );
}

#[test]
fn visual_selection_cuts_partial_messages_like_a_buffer() {
    let msg = |id: &str, text: &str| ChatMessage {
        id: id.to_string(),
        text: text.to_string(),
        ..Default::default()
    };
    let msgs = vec![msg("1", "one"), msg("2", "two"), msg("3", "three")];
    // Tail of "one" + head of "two", either direction.
    assert_eq!(
        visual_selection_text(&msgs, (0, 2), (1, 1), false),
        ("e\ntw".to_string(), 2)
    );
    assert_eq!(
        visual_selection_text(&msgs, (1, 1), (0, 2), false),
        ("e\ntw".to_string(), 2)
    );
    // Inside one message only.
    assert_eq!(
        visual_selection_text(&msgs, (2, 1), (2, 3), false),
        ("hre".to_string(), 1)
    );
    // Middle messages come along whole; partial join is a single newline.
    assert_eq!(
        visual_selection_text(&msgs, (0, 1), (2, 0), false),
        ("ne\ntwo\nt".to_string(), 3)
    );
    assert_eq!(visual_order((1, 1), (0, 2)), ((0, 2), (1, 1)));
    assert_eq!(visual_order((0, 2), (0, 1)), ((0, 1), (0, 2)));
    assert_eq!(
        visual_message_char_range((2, 3), (0, 1), false, 1),
        Some((0, usize::MAX))
    );
    assert_eq!(
        visual_message_char_range((2, 3), (0, 1), false, 0),
        Some((1, usize::MAX))
    );
    assert_eq!(
        visual_message_char_range((2, 3), (0, 1), false, 2),
        Some((0, 3))
    );
    assert_eq!(visual_message_char_range((2, 3), (0, 1), false, 3), None);
    assert_eq!(
        visual_message_char_range((2, 3), (0, 1), true, 2),
        Some((0, usize::MAX))
    );
    assert_eq!(clamp_char_offset("", 5), 0);
    assert_eq!(clamp_char_offset("hé", 99), 1);
    assert_eq!(char_range_to_bytes("héllo", 1, 2), Some(1..4));
    assert_eq!(char_range_to_bytes("héllo", 0, 99), Some(0..6));
    assert_eq!(char_range_to_bytes("", 0, 0), None);
}

#[test]
fn char_cursor_steps_and_wraps_across_messages() {
    let msg = |id: &str, text: &str| ChatMessage {
        id: id.to_string(),
        text: text.to_string(),
        ..Default::default()
    };
    let msgs = vec![
        msg("1", "ab"),
        msg("sys_2", "notice"),
        msg("3", ""),
        msg("4", "cd"),
    ];
    assert_eq!(step_char_cursor(&msgs, 0, 0, 1), (0, 1));
    // Wraps past the system notice onto the empty message, then onward.
    assert_eq!(step_char_cursor(&msgs, 0, 1, 1), (2, 0));
    assert_eq!(step_char_cursor(&msgs, 2, 0, 1), (3, 0));
    assert_eq!(step_char_cursor(&msgs, 3, 1, 1), (3, 1));
    // Backwards wraps to the previous message's last char.
    assert_eq!(step_char_cursor(&msgs, 3, 0, -1), (2, 0));
    assert_eq!(step_char_cursor(&msgs, 2, 0, -1), (0, 1));
    assert_eq!(step_char_cursor(&msgs, 0, 0, -1), (0, 0));
    // Out-of-range offsets clamp before stepping.
    assert_eq!(step_char_cursor(&msgs, 3, 99, -1), (3, 0));
    assert_eq!(step_char_cursor(&msgs, 9, 0, 1), (9, 0));
}

#[test]
fn word_motions_cross_messages_and_skip_system() {
    let msg = |id: &str, text: &str| ChatMessage {
        id: id.to_string(),
        text: text.to_string(),
        ..Default::default()
    };
    let msgs = vec![
        msg("1", "hello world"),
        msg("sys_2", "notice"),
        msg("3", "foo  bar!"),
        msg("4", ""),
        msg("5", "baz_qux end"),
    ];
    // w: next word start (punctuation is its own word; boundaries are space).
    assert_eq!(word_step(&msgs, (0, 0), 'w', false), (0, 6));
    assert_eq!(word_step(&msgs, (0, 6), 'w', false), (2, 0));
    assert_eq!(word_step(&msgs, (2, 0), 'w', false), (2, 5));
    assert_eq!(word_step(&msgs, (2, 5), 'w', false), (2, 8));
    assert_eq!(word_step(&msgs, (2, 8), 'w', false), (4, 0));
    assert_eq!(word_step(&msgs, (4, 0), 'w', false), (4, 8));
    assert_eq!(word_step(&msgs, (4, 8), 'w', false), (4, 10));
    assert_eq!(word_step(&msgs, (4, 10), 'w', false), (4, 10));
    // b: previous word start.
    assert_eq!(word_step(&msgs, (0, 6), 'b', false), (0, 0));
    assert_eq!(word_step(&msgs, (2, 0), 'b', false), (0, 6));
    assert_eq!(word_step(&msgs, (2, 5), 'b', false), (2, 0));
    assert_eq!(word_step(&msgs, (2, 8), 'b', false), (2, 5));
    assert_eq!(word_step(&msgs, (4, 0), 'b', false), (2, 8));
    assert_eq!(word_step(&msgs, (4, 8), 'b', false), (4, 0));
    assert_eq!(word_step(&msgs, (0, 0), 'b', false), (0, 0));
    // e: next word end.
    assert_eq!(word_step(&msgs, (0, 0), 'e', false), (0, 4));
    assert_eq!(word_step(&msgs, (0, 4), 'e', false), (0, 10));
    assert_eq!(word_step(&msgs, (0, 10), 'e', false), (2, 2));
    assert_eq!(word_step(&msgs, (2, 2), 'e', false), (2, 7));
    assert_eq!(word_step(&msgs, (2, 7), 'e', false), (2, 8));
    assert_eq!(word_step(&msgs, (2, 8), 'e', false), (4, 6));
    assert_eq!(word_step(&msgs, (4, 6), 'e', false), (4, 10));
    // W/B/E: whitespace-delimited words.
    assert_eq!(word_step(&msgs, (2, 5), 'w', true), (4, 0));
    assert_eq!(word_step(&msgs, (2, 2), 'e', true), (2, 8));
    assert_eq!(word_step(&msgs, (4, 0), 'b', true), (2, 5));
    assert_eq!(word_step(&msgs, (9, 0), 'w', false), (4, 10));
}

#[test]
fn copy_flash_fades_smoothly_from_full_to_gone() {
    assert_eq!(copy_flash_strength(0, 24), 0.0);
    assert_eq!(copy_flash_strength(10, 0), 0.0);
    assert_eq!(copy_flash_strength(24, 24), 1.0);
    assert_eq!(copy_flash_strength(99, 24), 1.0);
    assert!((copy_flash_strength(12, 24) - 0.5).abs() < 1e-6);
    assert!(copy_flash_strength(6, 24) < copy_flash_strength(12, 24));
    assert!(copy_flash_strength(18, 24) > copy_flash_strength(12, 24));
}

#[test]
fn preset_upsert_replaces_same_name_case_insensitively() {
    use olaz::gui::gpui_ui::{upsert_preset, MessagePreset};
    let mut presets = Vec::new();
    assert!(!upsert_preset(
        &mut presets,
        MessagePreset {
            name: "Greeting".into(),
            text: "hi".into(),
            path: String::new(),
            file: String::new(),
        }
    ));
    assert!(upsert_preset(
        &mut presets,
        MessagePreset {
            name: "greeting".into(),
            text: "hello".into(),
            path: String::new(),
            file: String::new(),
        }
    ));
    assert_eq!(presets.len(), 1);
    assert_eq!(presets[0].text, "hello");
}

#[test]
fn preset_kind_and_hint_cover_text_file_and_image() {
    use olaz::gui::gpui_ui::MessagePreset;
    let text = MessagePreset {
        name: "Hi".into(),
        text: "hello there".into(),
        path: String::new(),
        file: String::new(),
    };
    assert_eq!(text.kind(), "text");
    assert!(text.hint().starts_with("text · hello"));

    let file = MessagePreset {
        name: "Doc".into(),
        text: String::new(),
        path: "/tmp/report.pdf".into(),
        file: String::new(),
    };
    assert_eq!(file.kind(), "file");
    assert!(file.hint().contains("report.pdf"));

    let image = MessagePreset {
        name: "Pic".into(),
        text: "caption".into(),
        path: "/tmp/photo.png".into(),
        file: String::new(),
    };
    assert_eq!(image.kind(), "image");
    assert!(image.hint().contains("photo.png + caption"));
}

#[test]
fn preset_search_matches_name_text_and_path() {
    use olaz::gui::gpui_ui::{preset_search_score, MessagePreset};
    let preset = MessagePreset {
        name: "Invoice".into(),
        text: "please find attached".into(),
        path: "/tmp/invoice.pdf".into(),
        file: String::new(),
    };
    assert!(preset_search_score(&preset, "inv").is_some());
    assert!(preset_search_score(&preset, "attached").is_some());
    assert!(preset_search_score(&preset, "invoice.pdf").is_some());
    assert!(preset_search_score(&preset, "zzz").is_none());
}

#[test]
fn preset_matches_returns_all_matches_best_first() {
    use olaz::gui::gpui_ui::{preset_matches, MessagePreset};
    let presets = vec![
        MessagePreset { name: "invoice-old".into(), text: String::new(), path: String::new(), file: String::new() },
        MessagePreset { name: "greet".into(), text: "say invoice please".into(), path: String::new(), file: String::new() },
        MessagePreset { name: "Invoice".into(), text: String::new(), path: String::new(), file: String::new() },
        MessagePreset { name: "photo".into(), text: String::new(), path: String::new(), file: String::new() },
    ];
    let names: Vec<String> = preset_matches(&presets, "inv").iter().map(|p| p.name.clone()).collect();
    assert_eq!(names, vec!["Invoice", "invoice-old", "greet"]);
    // Empty prefix (bare `@`) lists everything, by name.
    let all: Vec<String> = preset_matches(&presets, "").iter().map(|p| p.name.to_lowercase()).collect();
    assert_eq!(all, vec!["greet", "invoice", "invoice-old", "photo"]);
    assert!(preset_matches(&presets, "zzz").is_empty());
}

#[test]
fn find_palette_queries_accept_phone_and_oa_shapes() {
    use olaz::gui::gpui_ui::{oa_search_query, phone_search_query};
    assert_eq!(phone_search_query("0912 345 678").as_deref(), Some("84912345678"));
    assert_eq!(phone_search_query("+84 912-345-678").as_deref(), Some("84912345678"));
    assert_eq!(phone_search_query("0912"), None);
    assert_eq!(phone_search_query("alice0912345678"), None);
    assert_eq!(phone_search_query("oa_123456789"), None);
    assert_eq!(oa_search_query("oa_123456789").as_deref(), Some("123456789"));
    assert_eq!(oa_search_query("123456789_0").as_deref(), Some("123456789"));
    assert_eq!(oa_search_query("not-an-id"), None);
    assert_eq!(oa_search_query(""), None);
}

#[test]
fn friendship_status_labels_are_english_and_distinct() {
    use olaz::chat::FriendshipStatus as FS;
    use olaz::gui::gpui_ui::friendship_status_label;
    assert_eq!(friendship_status_label(FS::Friend), "Friend");
    assert_eq!(friendship_status_label(FS::IncomingPending), "Incoming request");
    assert_eq!(friendship_status_label(FS::OutgoingPending), "Request sent");
    assert_eq!(friendship_status_label(FS::Stranger), "Not friends");
    assert_eq!(friendship_status_label(FS::Unknown), "Unknown");
}

#[test]
fn new_incoming_friend_requests_dedupe_and_prune() {
    use olaz::chat::{FriendRequestEntry, FriendshipStatus as FS};
    use olaz::gui::gpui_ui::detect_new_incoming_friend_requests;
    use std::collections::HashSet;
    let mk = |id: &str, incoming: bool| FriendRequestEntry {
        user_id: id.to_string(),
        display_name: id.to_string(),
        avatar: String::new(),
        message: String::new(),
        time_ms: 0,
        incoming,
    };
    let mut seen: HashSet<String> = HashSet::new();
    // First load: incoming entry + outgoing (ignored) + status hit for another user.
    let got = detect_new_incoming_friend_requests(
        &[mk("1", true), mk("2", false)],
        &[("3".to_string(), FS::IncomingPending), ("4".to_string(), FS::Stranger)],
        &mut seen,
    );
    assert_eq!(got, vec!["1".to_string(), "3".to_string()]);
    // Same load again: nothing new.
    let got = detect_new_incoming_friend_requests(
        &[mk("1", true)],
        &[("3".to_string(), FS::IncomingPending)],
        &mut seen,
    );
    assert!(got.is_empty());
    // "1" disappears (handled elsewhere): pruned, so a later re-request notifies again.
    let got = detect_new_incoming_friend_requests(&[], &[], &mut seen);
    assert!(got.is_empty() && seen.is_empty());
    let got = detect_new_incoming_friend_requests(&[mk("1", true)], &[], &mut seen);
    assert_eq!(got, vec!["1".to_string()]);
}

#[test]
fn merge_highlight_ranges_sorts_and_drops_search_overlapping_selection() {
    use olaz::gui::gpui_ui::merge_highlight_ranges;
    // Selection sits before/inside search ranges: output must be sorted by
    // start and non-overlapping (GPUI panics in text shaping otherwise).
    let merged = merge_highlight_ranges(vec![5..8, 12..15], Some(6..7));
    assert_eq!(merged, vec![(6..7, true), (12..15, false)]);
    // Selection after all matches.
    let merged = merge_highlight_ranges(vec![0..2, 4..6], Some(9..10));
    assert_eq!(merged, vec![(0..2, false), (4..6, false), (9..10, true)]);
    // No selection: untouched.
    let merged = merge_highlight_ranges(vec![1..3], None);
    assert_eq!(merged, vec![(1..3, false)]);
}

#[test]
fn preset_file_helpers_sanitize_tokenize_and_scan() {
    use olaz::gui::gpui_ui::{
        merged_presets, preset_file_destination, preset_token_prefix, sanitize_preset_name,
        scan_preset_files, MessagePreset,
    };
    assert_eq!(sanitize_preset_name("Hello World"), "Hello-World");
    assert_eq!(sanitize_preset_name("../evil/path.txt"), "evil-path-txt");
    assert_eq!(sanitize_preset_name("  a/b:c  "), "a-b-c");
    assert_eq!(sanitize_preset_name("..."), "");
    let dest = preset_file_destination(
        std::path::Path::new("presets"),
        "My Pic",
        Some(std::path::Path::new("/tmp/x.PNG")),
    );
    assert_eq!(dest.map(|p| p.to_string_lossy().into_owned()), Some("presets/My-Pic.PNG".to_string()));
    let dest = preset_file_destination(std::path::Path::new("presets"), "hi", None);
    assert_eq!(dest.map(|p| p.to_string_lossy().into_owned()), Some("presets/hi.txt".to_string()));
    assert_eq!(preset_token_prefix("see @invoice"), Some("invoice".to_string()));
    assert_eq!(preset_token_prefix("@my-preset_1"), Some("my-preset_1".to_string()));
    assert_eq!(preset_token_prefix("mail me@example.com"), None);
    assert_eq!(preset_token_prefix("no token"), None);

    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("greet.txt"), "hello there").expect("write");
    std::fs::write(dir.path().join("photo.png"), b"\x89PNG").expect("write");
    std::fs::write(dir.path().join("report.pdf"), b"%PDF").expect("write");
    std::fs::write(dir.path().join(".hidden"), "x").expect("write");
    let scanned = scan_preset_files(dir.path());
    assert_eq!(scanned.len(), 3);
    let greet = &scanned[0];
    assert_eq!(greet.name, "greet");
    assert_eq!(greet.text, "hello there");
    assert_eq!(greet.kind(), "text");
    assert!(greet.file.ends_with("greet.txt"));
    let photo = scanned.iter().find(|p| p.name == "photo").expect("photo");
    assert_eq!(photo.kind(), "image");
    assert_eq!(photo.text, "");

    // File wins by name; a saved caption combo (text+path) overrides the file.
    let saved = vec![
        MessagePreset { name: "greet".into(), text: "stale".into(), path: String::new(), file: String::new() },
        MessagePreset { name: "photo".into(), text: "cap".into(), path: "/tmp/photo.png".into(), file: String::new() },
        MessagePreset { name: "legacy".into(), text: "old".into(), path: String::new(), file: String::new() },
    ];
    let merged = merged_presets(&scanned, &saved);
    assert_eq!(merged.len(), 4);
    let by_name = |n: &str| merged.iter().find(|p| p.name == n).expect(n).clone();
    assert_eq!(by_name("greet").text, "hello there");
    assert_eq!(by_name("photo").text, "cap");
    assert_eq!(by_name("legacy").text, "old");
}

#[test]
fn preset_token_at_cursor_matches_token_ending_at_cursor() {
    use olaz::gui::gpui_ui::preset_token_at_cursor;
    // Token at end of text / at cursor in the middle of longer text.
    assert_eq!(preset_token_at_cursor("hi @meet", 8), Some(("meet".to_string(), 3)));
    assert_eq!(preset_token_at_cursor("@hello rest", 6), Some(("hello".to_string(), 0)));
    // Cursor before token end: only the part before the cursor counts.
    assert_eq!(preset_token_at_cursor("@hello", 3), Some(("he".to_string(), 0)));
    // Not at a token start: email-like, no @, empty name, trailing space.
    assert_eq!(preset_token_at_cursor("me@example", 10), None);
    assert_eq!(preset_token_at_cursor("hello", 5), None);
    // Bare `@` opens the full list (empty prefix).
    assert_eq!(preset_token_at_cursor("@", 1), Some((String::new(), 0)));
    assert_eq!(preset_token_at_cursor("hi @", 4), Some((String::new(), 3)));
    assert_eq!(preset_token_at_cursor("me@", 3), None);
    assert_eq!(preset_token_at_cursor("@hi ", 4), None);
    // Multibyte before the token keeps byte indices valid.
    assert_eq!(preset_token_at_cursor("chào @hi", 9), Some(("hi".to_string(), 6)));
}

#[test]
fn preferred_mono_font_skips_menlo_and_falls_back_to_system_ui() {
    let installed = vec!["Menlo".to_string(), "JetBrainsMono Nerd Font Mono".to_string()];
    assert_eq!(preferred_mono_font(&installed), "JetBrainsMono Nerd Font Mono");
    assert_eq!(preferred_mono_font(&["Menlo".to_string()]), ".SystemUIFont");
    assert_eq!(preferred_mono_font(&[]), ".SystemUIFont");
}

#[test]
fn theme_aliases_resolve_to_canonical_ids() {
    assert_eq!(canonical_theme_id(""), "dark");
    assert_eq!(canonical_theme_id("dark"), "dark");
    assert_eq!(canonical_theme_id("one-dark"), "dark");
    assert_eq!(canonical_theme_id("light"), "light");
    assert_eq!(canonical_theme_id("One Light"), "light");
    assert_eq!(canonical_theme_id("system"), "system");
    assert_eq!(canonical_theme_id("GitHub-Dark"), "github-dark");
    assert_eq!(canonical_theme_id("github_light"), "github-light");
    assert_eq!(canonical_theme_id("kanagawa"), "kanagawa");
    assert_eq!(canonical_theme_id("Rosé Pine"), "rose-pine");
    assert_eq!(canonical_theme_id("rose_pine"), "rose-pine");
    assert_eq!(canonical_theme_id("tokyo-night"), "tokyo-night");
    assert_eq!(canonical_theme_id("nord"), "nord");
    assert_eq!(canonical_theme_id("not-a-theme"), "dark");
}
