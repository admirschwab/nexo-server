use super::*;
use crate::test_support::{drain, is_online, test_state, TestUser};
use serde_json::json;

#[test]
fn everyone_gets_the_list_sorted_by_nickname() {
    let state = test_state();
    let carol = TestUser::new(3, "carol");
    let alice = TestUser::new(1, "Alice");
    let bob = TestUser::new(2, "bob");

    let mut inboxes = [
        carol.connect(&state, 3, 8),
        alice.connect(&state, 1, 8),
        bob.connect(&state, 2, 8),
    ];

    broadcast_online_users(&state);

    // Groß-/Kleinschreibung spielt für die Reihenfolge keine Rolle
    let expected = json!({
        "type": "online_users",
        "users": [
            { "public_key": alice.public_key(), "nickname": "Alice", "connection_id": 1 },
            { "public_key": bob.public_key(), "nickname": "bob", "connection_id": 2 },
            { "public_key": carol.public_key(), "nickname": "carol", "connection_id": 3 },
        ]
    });

    for inbox in &mut inboxes {
        assert_eq!(drain(inbox), [expected.clone()]);
    }
}

#[test]
fn list_contains_nothing_but_key_nickname_and_connection() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let mut inbox = alice.connect(&state, 7, 8);

    broadcast_online_users(&state);

    let message = drain(&mut inbox).remove(0);
    let user = message["users"][0].as_object().unwrap();

    let mut fields: Vec<&str> = user.keys().map(String::as_str).collect();
    fields.sort();

    assert_eq!(fields, ["connection_id", "nickname", "public_key"]);
}

#[test]
fn clients_with_a_full_buffer_are_removed() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let bob = TestUser::new(2, "bob");

    let mut alice_inbox = alice.connect(&state, 1, 8);
    // Bob liest nicht, sein Puffer ist nach einer Nachricht voll
    let _bob_inbox = bob.connect(&state, 2, 1);

    broadcast_online_users(&state);
    assert!(is_online(&state, &bob.public_key()));

    broadcast_online_users(&state);
    assert!(!is_online(&state, &bob.public_key()));
    assert!(is_online(&state, &alice.public_key()));

    assert_eq!(drain(&mut alice_inbox).len(), 2);
}

#[test]
fn closed_connection_is_not_treated_as_full() {
    // Eine Verbindung, die gerade aufräumt, entfernt sich selbst aus der Liste
    let state = test_state();
    let alice = TestUser::new(1, "alice");

    drop(alice.connect(&state, 1, 8));

    broadcast_online_users(&state);

    assert!(is_online(&state, &alice.public_key()));
}
