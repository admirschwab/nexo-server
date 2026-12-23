// Das JSON-Format, wie es über den WebSocket geht. Der Client (nexo-cli,
// src/models/protocol.rs) verlässt sich genau darauf. Schlägt hier ein Test fehl,
// passen ältere Clients nicht mehr zum Server.

use super::*;
use serde_json::{json, to_value};

#[test]
fn server_messages_have_the_expected_format() {
    let cases = [
        (
            ServerMessage::Challenge { challenge: "ab".into() },
            json!({ "type": "challenge", "challenge": "ab" }),
        ),
        (
            ServerMessage::AuthOk { nickname: "alice".into() },
            json!({ "type": "auth_ok", "nickname": "alice" }),
        ),
        (
            ServerMessage::AuthError { reason: "nope".into() },
            json!({ "type": "auth_error", "reason": "nope" }),
        ),
        (
            ServerMessage::OnlineUsers {
                users: vec![OnlineUserInfo {
                    public_key: "aa".into(),
                    nickname: "alice".into(),
                    connection_id: u64::MAX,
                }],
            },
            json!({
                "type": "online_users",
                "users": [{ "public_key": "aa", "nickname": "alice", "connection_id": u64::MAX }]
            }),
        ),
        (
            ServerMessage::Received { from: "aa".into(), payload: "{}".into() },
            json!({ "type": "received", "from": "aa", "payload": "{}" }),
        ),
        (
            ServerMessage::NotDelivered { to: "bb".into() },
            json!({ "type": "not_delivered", "to": "bb" }),
        ),
        (
            ServerMessage::RateLimited { to: "bb".into() },
            json!({ "type": "rate_limited", "to": "bb" }),
        ),
    ];

    for (message, expected) in cases {
        assert_eq!(to_value(&message).unwrap(), expected);
    }
}

#[test]
fn auth_is_read_with_and_without_version() {
    let current: ClientMessage = serde_json::from_str(
        r#"{"type":"auth","public_key":"aa","signature":"bb","version":"0.2.6"}"#,
    )
    .unwrap();

    assert!(matches!(
        current,
        ClientMessage::Auth { ref public_key, ref signature, version: Some(ref version) }
            if public_key == "aa" && signature == "bb" && version == "0.2.6"
    ));

    // Clients vor 0.2.0 schicken keine Version
    let old: ClientMessage =
        serde_json::from_str(r#"{"type":"auth","public_key":"aa","signature":"bb"}"#).unwrap();

    assert!(matches!(old, ClientMessage::Auth { version: None, .. }));
}

#[test]
fn send_is_read() {
    let message: ClientMessage =
        serde_json::from_str(r#"{"type":"send","to":"bb","payload":"secret"}"#).unwrap();

    assert!(matches!(
        message,
        ClientMessage::Send { ref to, ref payload } if to == "bb" && payload == "secret"
    ));
}

#[test]
fn unknown_or_incomplete_client_messages_are_rejected() {
    for text in [
        r#"{"type":"broadcast","payload":"x"}"#,
        r#"{"type":"send","to":"bb"}"#,
        r#"{"type":"auth","public_key":"aa"}"#,
        r#"{"to":"bb","payload":"x"}"#,
        r#"not json"#,
    ] {
        assert!(serde_json::from_str::<ClientMessage>(text).is_err(), "{text}");
    }
}

#[test]
fn contexts_are_unchanged() {
    // Eine Änderung hier macht alle bestehenden Signaturen der Clients ungültig
    assert_eq!(AUTH_CONTEXT, b"nexo-auth-v1");
    assert_eq!(REGISTER_CONTEXT, b"nexo-register-v1");
    assert_eq!(UNREGISTER_CONTEXT, b"nexo-unregister-v1");
}
