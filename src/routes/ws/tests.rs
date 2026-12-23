// Prüfung der Anmeldung (Challenge-Response). Der WebSocket selbst wird hier
// nicht aufgebaut, getestet wird die Prüfung der Antwort.

use super::*;
use crate::models::protocol::REGISTER_CONTEXT;
use crate::test_support::{test_state, TestUser};
use ed25519_dalek::Signer;

const CHALLENGE: [u8; 32] = [7; 32];

fn auth_signature(user: &TestUser, context: &[u8], challenge: &[u8; 32]) -> String {
    hex::encode(user.key.sign(&[context, challenge.as_slice()].concat()).to_bytes())
}

#[test]
fn correct_answer_logs_in_with_the_registered_nickname() {
    let state = test_state();
    let alice = TestUser::new(1, "Alice");
    alice.insert_into(&state);

    let signature = auth_signature(&alice, AUTH_CONTEXT, &CHALLENGE);

    assert_eq!(verify_auth(&state, &alice.public_key(), &signature, &CHALLENGE), Ok("Alice".to_string()));
}

#[test]
fn answer_to_another_challenge_is_rejected() {
    // Eine mitgeschnittene Anmeldung lässt sich nicht wiederverwenden
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    alice.insert_into(&state);

    let old = auth_signature(&alice, AUTH_CONTEXT, &[8; 32]);

    assert_eq!(
        verify_auth(&state, &alice.public_key(), &old, &CHALLENGE),
        Err("Authentication failed")
    );
}

#[test]
fn signature_without_the_auth_context_is_rejected() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    alice.insert_into(&state);

    for context in [&b""[..], REGISTER_CONTEXT] {
        let signature = auth_signature(&alice, context, &CHALLENGE);

        assert_eq!(
            verify_auth(&state, &alice.public_key(), &signature, &CHALLENGE),
            Err("Authentication failed")
        );
    }
}

#[test]
fn nobody_can_log_in_as_someone_else() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let mallory = TestUser::new(2, "mallory");
    alice.insert_into(&state);
    mallory.insert_into(&state);

    let signature = auth_signature(&mallory, AUTH_CONTEXT, &CHALLENGE);

    assert_eq!(
        verify_auth(&state, &alice.public_key(), &signature, &CHALLENGE),
        Err("Authentication failed")
    );
}

#[test]
fn unregistered_key_is_rejected() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");

    let signature = auth_signature(&alice, AUTH_CONTEXT, &CHALLENGE);

    assert_eq!(
        verify_auth(&state, &alice.public_key(), &signature, &CHALLENGE),
        Err("This identity is not registered on the server")
    );
}

#[test]
fn malformed_answer_is_rejected() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    alice.insert_into(&state);

    let key = alice.public_key();
    let signature = auth_signature(&alice, AUTH_CONTEXT, &CHALLENGE);

    assert_eq!(verify_auth(&state, "not hex", &signature, &CHALLENGE), Err("Invalid public key"));
    assert_eq!(verify_auth(&state, &key[..62], &signature, &CHALLENGE), Err("Invalid public key"));
    assert_eq!(verify_auth(&state, &key, "not hex", &CHALLENGE), Err("Invalid signature"));
    assert_eq!(verify_auth(&state, &key, &signature[..126], &CHALLENGE), Err("Invalid signature"));
}
