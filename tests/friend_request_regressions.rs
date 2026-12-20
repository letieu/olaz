//! Regressions for friend-request action gating + status parsing.
//! Pure logic only: no network, no real `session.json`.

use olaz::chat::{
    parse_friendship_status_response, FriendRequestAction, FriendshipStatus as FS,
};
use serde_json::json;

#[test]
fn friend_request_action_allows_only_the_matching_status() {
    use FriendRequestAction::*;
    for action in [Send, Accept, Reject, Undo] {
        assert!(!action.allows(FS::Unknown), "{action:?} must not run when unknown");
        assert!(!action.allows(FS::Friend), "{action:?} must not run for a friend");
    }
    assert!(Send.allows(FS::Stranger));
    assert!(!Send.allows(FS::IncomingPending));
    assert!(!Send.allows(FS::OutgoingPending));

    assert!(Accept.allows(FS::IncomingPending));
    assert!(Reject.allows(FS::IncomingPending));
    assert!(!Accept.allows(FS::OutgoingPending));
    assert!(!Reject.allows(FS::Stranger));

    assert!(Undo.allows(FS::OutgoingPending));
    assert!(!Undo.allows(FS::IncomingPending));
    assert!(!Undo.allows(FS::Stranger));
}

#[test]
fn parse_friendship_status_response_reads_wire_flags() {
    assert_eq!(
        parse_friendship_status_response(&json!({"data": {"data": {"is_friend": 1}}})),
        FS::Friend
    );
    assert_eq!(
        parse_friendship_status_response(&json!({"data": {"is_requesting": 1}})),
        FS::IncomingPending
    );
    assert_eq!(
        parse_friendship_status_response(&json!({"isRequested": true})),
        FS::OutgoingPending
    );
    assert_eq!(
        parse_friendship_status_response(&json!({"data": {"is_friend": 0}})),
        FS::Stranger
    );
}

#[test]
fn parse_friend_request_list_reads_userid_map_shape() {
    use olaz::chat::parse_friend_request_list;
    let wire = json!({
        "error_code": 0,
        "data": {
            "111": {"userId": "111", "displayName": "An", "avatar": "https://cdn/a.jpg",
                    "fReqInfo": {"message": "hello", "src": 2, "time": 1700000000000i64}},
            "222": {"displayName": "Bình", "fReqInfo": {"message": "", "time": 1700000001000i64}}
        }
    });
    let entries = parse_friend_request_list(&wire, false);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].user_id, "111");
    assert_eq!(entries[0].display_name, "An");
    assert_eq!(entries[0].message, "hello");
    assert_eq!(entries[0].time_ms, 1700000000000);
    assert!(!entries[0].incoming);
    assert_eq!(entries[1].user_id, "222");
    assert_eq!(entries[1].display_name, "Bình");
}

#[test]
fn parse_friend_request_list_error_112_is_empty_not_error() {
    use olaz::chat::parse_friend_request_list;
    assert!(parse_friend_request_list(&json!({"error_code": 112}), true).is_empty());
    assert!(parse_friend_request_list(&json!({"data": {"data": {}}}), false).is_empty());
}
