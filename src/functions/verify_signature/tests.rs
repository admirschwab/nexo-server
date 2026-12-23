use super::*;
use crate::models::protocol::{REGISTER_CONTEXT, UNREGISTER_CONTEXT};
use crate::test_support::TestUser;

#[test]
fn valid_signature_returns_the_public_key() {
    let alice = TestUser::new(1, "alice");
    let signature = alice.sign(REGISTER_CONTEXT, b"alice");

    assert_eq!(
        verify_signature(&alice.public_key(), &signature, REGISTER_CONTEXT, b"alice"),
        Ok(*alice.key.verifying_key().as_bytes())
    );
}

#[test]
fn signature_over_other_data_is_rejected() {
    let alice = TestUser::new(1, "alice");
    let signature = alice.sign(REGISTER_CONTEXT, b"alice");

    assert_eq!(
        verify_signature(&alice.public_key(), &signature, REGISTER_CONTEXT, b"mallory"),
        Err(StatusCode::UNAUTHORIZED)
    );
}

#[test]
fn signature_for_another_purpose_is_rejected() {
    // Eine Signatur zum Registrieren darf kein Konto löschen (und umgekehrt)
    let alice = TestUser::new(1, "alice");

    assert_eq!(
        verify_signature(&alice.public_key(), &alice.sign(REGISTER_CONTEXT, &[]), UNREGISTER_CONTEXT, &[]),
        Err(StatusCode::UNAUTHORIZED)
    );
    assert_eq!(
        verify_signature(&alice.public_key(), &alice.sign(UNREGISTER_CONTEXT, b"alice"), REGISTER_CONTEXT, b"alice"),
        Err(StatusCode::UNAUTHORIZED)
    );
}

#[test]
fn signature_of_another_key_is_rejected() {
    let alice = TestUser::new(1, "alice");
    let mallory = TestUser::new(2, "mallory");

    assert_eq!(
        verify_signature(&alice.public_key(), &mallory.sign(UNREGISTER_CONTEXT, &[]), UNREGISTER_CONTEXT, &[]),
        Err(StatusCode::UNAUTHORIZED)
    );
}

#[test]
fn tampered_signature_is_rejected() {
    let alice = TestUser::new(1, "alice");
    let mut signature = hex::decode(alice.unregister_signature()).unwrap();
    signature[10] ^= 1;

    assert_eq!(
        verify_signature(&alice.public_key(), &hex::encode(signature), UNREGISTER_CONTEXT, &[]),
        Err(StatusCode::UNAUTHORIZED)
    );
}

#[test]
fn malformed_input_is_a_bad_request() {
    let alice = TestUser::new(1, "alice");
    let key = alice.public_key();
    let signature = alice.unregister_signature();

    for (public_key, signature) in [
        ("not hex", signature.as_str()),
        ("", signature.as_str()),
        // 31 statt 32 Bytes
        (&key[..62], signature.as_str()),
        (key.as_str(), "not hex"),
        (key.as_str(), ""),
        // 63 statt 64 Bytes
        (key.as_str(), &signature[..126]),
    ] {
        assert_eq!(
            verify_signature(public_key, signature, UNREGISTER_CONTEXT, &[]),
            Err(StatusCode::BAD_REQUEST),
            "{public_key:?} / {signature:?}"
        );
    }
}

#[test]
fn uppercase_hex_is_accepted() {
    // Der Server speichert danach immer die klein geschriebene Form
    // (siehe register: hex::encode des zurückgegebenen Schlüssels)
    let alice = TestUser::new(1, "alice");

    assert!(verify_signature(
        &alice.public_key().to_uppercase(),
        &alice.unregister_signature(),
        UNREGISTER_CONTEXT,
        &[]
    )
    .is_ok());
}
