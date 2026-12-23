use super::*;
use crate::test_support::{address, is_registered, test_state, TestUser};

fn request(user: &TestUser) -> RegisterRequest {
    RegisterRequest {
        public_key: user.public_key(),
        nickname: user.nickname.clone(),
        signature: user.register_signature(),
        // Hoch genug für eine eventuell vorhandene Datei min_client_version
        version: Some("999.0.0".to_string()),
    }
}

async fn send(state: &Arc<AppState>, request: RegisterRequest) -> StatusCode {
    send_from(state, 1, request).await
}

async fn send_from(state: &Arc<AppState>, client: u8, request: RegisterRequest) -> StatusCode {
    register(State(state.clone()), ConnectInfo(address(client)), HeaderMap::new(), Json(request))
        .await
        .status()
}

#[tokio::test]
async fn valid_registration_is_stored() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");

    assert_eq!(send(&state, request(&alice)).await, StatusCode::CREATED);
    assert!(is_registered(&state, &alice.public_key()));
}

#[tokio::test]
async fn nickname_is_unique_ignoring_case() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let impostor = TestUser::new(2, "ALICE");

    assert_eq!(send(&state, request(&alice)).await, StatusCode::CREATED);
    assert_eq!(send(&state, request(&impostor)).await, StatusCode::CONFLICT);
    assert!(!is_registered(&state, &impostor.public_key()));
}

#[tokio::test]
async fn key_can_only_be_registered_once() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let second_name = TestUser { nickname: "alice2".to_string(), ..TestUser::new(1, "") };

    assert_eq!(send(&state, request(&alice)).await, StatusCode::CREATED);
    assert_eq!(send(&state, request(&second_name)).await, StatusCode::CONFLICT);
}

#[tokio::test]
async fn key_in_upper_case_is_the_same_key() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let second_name = TestUser { nickname: "alice2".to_string(), ..TestUser::new(1, "") };

    let upper = RegisterRequest {
        public_key: alice.public_key().to_uppercase(),
        ..request(&alice)
    };

    assert_eq!(send(&state, upper).await, StatusCode::CREATED);
    // Gespeichert wird die klein geschriebene Form ...
    assert!(is_registered(&state, &alice.public_key()));
    // ... deshalb lässt sich derselbe Schlüssel nicht noch einmal registrieren
    assert_eq!(send(&state, request(&second_name)).await, StatusCode::CONFLICT);
}

#[tokio::test]
async fn invalid_nickname_is_rejected() {
    let state = test_state();

    for (client, nickname) in (1..).zip(["ab", "with space", "émile", &"x".repeat(21)]) {
        let user = TestUser::new(1, nickname);

        // Jeder Versuch von einer anderen IP, damit das Limit nicht greift
        assert_eq!(send_from(&state, client, request(&user)).await, StatusCode::BAD_REQUEST, "{nickname:?}");
    }
}

#[tokio::test]
async fn signature_must_cover_the_nickname() {
    // Wer eine Registrierung abfängt, kann damit keinen anderen Nickname belegen
    let state = test_state();
    let alice = TestUser::new(1, "alice");

    let changed = RegisterRequest {
        nickname: "bob".to_string(),
        ..request(&alice)
    };

    assert_eq!(send(&state, changed).await, StatusCode::UNAUTHORIZED);
    assert!(!is_registered(&state, &alice.public_key()));
}

#[tokio::test]
async fn nobody_can_register_someone_elses_key() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let mallory = TestUser::new(2, "alice");

    let forged = RegisterRequest {
        public_key: alice.public_key(),
        ..request(&mallory)
    };

    assert_eq!(send(&state, forged).await, StatusCode::UNAUTHORIZED);
    assert!(!is_registered(&state, &alice.public_key()));
}

#[tokio::test]
async fn unregister_signature_cannot_register() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");

    let wrong_purpose = RegisterRequest {
        signature: alice.unregister_signature(),
        ..request(&alice)
    };

    assert_eq!(send(&state, wrong_purpose).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn too_many_attempts_from_one_ip_are_refused() {
    let state = test_state();

    // 5 am Stück sind erlaubt, auch fehlgeschlagene zählen
    for seed in 1..=5 {
        let user = TestUser::new(seed, &format!("user{seed}"));
        assert_eq!(send_from(&state, 1, request(&user)).await, StatusCode::CREATED);
    }

    let sixth = TestUser::new(6, "user6");
    assert_eq!(send_from(&state, 1, request(&sixth)).await, StatusCode::TOO_MANY_REQUESTS);
    assert!(!is_registered(&state, &sixth.public_key()));

    // Eine andere IP ist davon nicht betroffen
    assert_eq!(send_from(&state, 2, request(&sixth)).await, StatusCode::CREATED);
}
