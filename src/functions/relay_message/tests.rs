use super::*;
use crate::test_support::{drain, is_online, test_state, TestUser};
use serde_json::json;

const ALICE_CONNECTION: u64 = 111;
const BOB_CONNECTION: u64 = 222;

#[test]
fn message_reaches_the_recipient_with_the_real_sender() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let bob = TestUser::new(2, "bob");
    let mut alice_inbox = alice.connect(&state, ALICE_CONNECTION, 8);
    let mut bob_inbox = bob.connect(&state, BOB_CONNECTION, 8);

    assert!(relay_message(&state, &alice.public_key(), ALICE_CONNECTION, bob.public_key(), "secret".into(), false));

    // "from" setzt der Server anhand der Anmeldung, nicht der Client
    assert_eq!(
        drain(&mut bob_inbox),
        [json!({ "type": "received", "from": alice.public_key(), "payload": "secret" })]
    );
    // Bei Erfolg bekommt der Absender keine Rückmeldung
    assert!(drain(&mut alice_inbox).is_empty());
}

#[test]
fn offline_recipient_is_reported_and_nothing_is_kept() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let bob = TestUser::new(2, "bob");
    let mut alice_inbox = alice.connect(&state, ALICE_CONNECTION, 8);

    assert!(relay_message(&state, &alice.public_key(), ALICE_CONNECTION, bob.public_key(), "hi".into(), false));

    assert_eq!(drain(&mut alice_inbox), [json!({ "type": "not_delivered", "to": bob.public_key() })]);

    // Kommt Bob danach online, bekommt er nichts nachgeliefert
    let mut bob_inbox = bob.connect(&state, BOB_CONNECTION, 8);
    assert!(drain(&mut bob_inbox).is_empty());
}

#[test]
fn rate_limited_message_is_dropped_and_reported() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let bob = TestUser::new(2, "bob");
    let mut alice_inbox = alice.connect(&state, ALICE_CONNECTION, 8);
    let mut bob_inbox = bob.connect(&state, BOB_CONNECTION, 8);

    assert!(relay_message(&state, &alice.public_key(), ALICE_CONNECTION, bob.public_key(), "spam".into(), true));

    assert!(drain(&mut bob_inbox).is_empty());
    assert_eq!(drain(&mut alice_inbox), [json!({ "type": "rate_limited", "to": bob.public_key() })]);
}

#[test]
fn oversized_payload_is_dropped_silently() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let bob = TestUser::new(2, "bob");
    let mut alice_inbox = alice.connect(&state, ALICE_CONNECTION, 8);
    let mut bob_inbox = bob.connect(&state, BOB_CONNECTION, 8);

    let too_big = "x".repeat(MAX_PAYLOAD_LENGTH + 1);
    assert!(relay_message(&state, &alice.public_key(), ALICE_CONNECTION, bob.public_key(), too_big, false));

    assert!(drain(&mut bob_inbox).is_empty());
    assert!(drain(&mut alice_inbox).is_empty());

    // Genau an der Grenze geht es noch durch
    let just_fits = "x".repeat(MAX_PAYLOAD_LENGTH);
    assert!(relay_message(&state, &alice.public_key(), ALICE_CONNECTION, bob.public_key(), just_fits, false));
    assert_eq!(drain(&mut bob_inbox).len(), 1);
}

#[test]
fn replaced_connection_can_no_longer_send() {
    // Alice hat sich neu verbunden. Die alte Verbindung darf nicht mehr in ihrem
    // Namen schicken und soll sich beenden.
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let bob = TestUser::new(2, "bob");
    let _alice_inbox = alice.connect(&state, ALICE_CONNECTION, 8);
    let mut bob_inbox = bob.connect(&state, BOB_CONNECTION, 8);

    assert!(!relay_message(&state, &alice.public_key(), 999, bob.public_key(), "old".into(), false));
    assert!(drain(&mut bob_inbox).is_empty());
    // Die neue Verbindung bleibt bestehen
    assert!(is_online(&state, &alice.public_key()));
}

#[test]
fn sender_who_is_not_online_cannot_send() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let bob = TestUser::new(2, "bob");
    let mut bob_inbox = bob.connect(&state, BOB_CONNECTION, 8);

    assert!(!relay_message(&state, &alice.public_key(), ALICE_CONNECTION, bob.public_key(), "hi".into(), false));
    assert!(drain(&mut bob_inbox).is_empty());
}

#[test]
fn recipient_who_stopped_reading_is_disconnected() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let bob = TestUser::new(2, "bob");
    let mut alice_inbox = alice.connect(&state, ALICE_CONNECTION, 8);
    // Bobs Puffer fasst nur eine Nachricht, und Bob liest nicht
    let _bob_inbox = bob.connect(&state, BOB_CONNECTION, 1);

    assert!(relay_message(&state, &alice.public_key(), ALICE_CONNECTION, bob.public_key(), "1".into(), false));
    assert!(drain(&mut alice_inbox).is_empty());

    assert!(relay_message(&state, &alice.public_key(), ALICE_CONNECTION, bob.public_key(), "2".into(), false));

    assert!(!is_online(&state, &bob.public_key()));
    assert_eq!(drain(&mut alice_inbox), [json!({ "type": "not_delivered", "to": bob.public_key() })]);
}

#[test]
fn sender_who_stopped_reading_is_disconnected() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let bob = TestUser::new(2, "bob");
    // Alice liest ihre eigenen Rückmeldungen nicht
    let _alice_inbox = alice.connect(&state, ALICE_CONNECTION, 1);

    assert!(relay_message(&state, &alice.public_key(), ALICE_CONNECTION, bob.public_key(), "1".into(), false));
    assert!(!relay_message(&state, &alice.public_key(), ALICE_CONNECTION, bob.public_key(), "2".into(), false));

    assert!(!is_online(&state, &alice.public_key()));
}

#[test]
fn messages_to_yourself_work_like_any_other() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let mut alice_inbox = alice.connect(&state, ALICE_CONNECTION, 8);

    assert!(relay_message(&state, &alice.public_key(), ALICE_CONNECTION, alice.public_key(), "note".into(), false));

    assert_eq!(
        drain(&mut alice_inbox),
        [json!({ "type": "received", "from": alice.public_key(), "payload": "note" })]
    );
}
