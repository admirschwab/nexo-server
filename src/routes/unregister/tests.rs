use super::*;
use crate::test_support::{address, drain, is_online, is_registered, test_state, TestUser};

fn request(user: &TestUser) -> UnregisterRequest {
    UnregisterRequest {
        public_key: user.public_key(),
        signature: user.unregister_signature(),
    }
}

async fn send(state: &Arc<AppState>, request: UnregisterRequest) -> StatusCode {
    match unregister(State(state.clone()), ConnectInfo(address(1)), HeaderMap::new(), Json(request)).await {
        Ok(status) | Err(status) => status,
    }
}

#[tokio::test]
async fn account_is_deleted_and_nickname_is_free_again() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    alice.insert_into(&state);

    assert_eq!(send(&state, request(&alice)).await, StatusCode::NO_CONTENT);
    assert!(!is_registered(&state, &alice.public_key()));

    // Jemand anderes kann den Nickname jetzt nehmen
    TestUser::new(2, "alice").insert_into(&state);
}

#[tokio::test]
async fn unknown_account_is_not_found() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");

    assert_eq!(send(&state, request(&alice)).await, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn deleting_twice_reports_not_found() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    alice.insert_into(&state);

    assert_eq!(send(&state, request(&alice)).await, StatusCode::NO_CONTENT);
    assert_eq!(send(&state, request(&alice)).await, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn nobody_can_delete_someone_elses_account() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let mallory = TestUser::new(2, "mallory");
    alice.insert_into(&state);

    let forged = UnregisterRequest {
        public_key: alice.public_key(),
        signature: mallory.unregister_signature(),
    };

    assert_eq!(send(&state, forged).await, StatusCode::UNAUTHORIZED);
    assert!(is_registered(&state, &alice.public_key()));
}

#[tokio::test]
async fn register_signature_cannot_delete() {
    // Die Signatur aus der Registrierung kennt der Server. Damit darf er (oder wer
    // sie mitgelesen hat) das Konto nicht löschen können.
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    alice.insert_into(&state);

    let replayed = UnregisterRequest {
        public_key: alice.public_key(),
        signature: alice.register_signature(),
    };

    assert_eq!(send(&state, replayed).await, StatusCode::UNAUTHORIZED);
    assert!(is_registered(&state, &alice.public_key()));
}

#[tokio::test]
async fn malformed_request_is_a_bad_request() {
    let state = test_state();

    let malformed = UnregisterRequest {
        public_key: "not hex".to_string(),
        signature: "00".to_string(),
    };

    assert_eq!(send(&state, malformed).await, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn online_user_is_disconnected_and_others_are_told() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    let bob = TestUser::new(2, "bob");
    alice.insert_into(&state);

    let mut alice_inbox = alice.connect(&state, 1, 8);
    let mut bob_inbox = bob.connect(&state, 2, 8);

    assert_eq!(send(&state, request(&alice)).await, StatusCode::NO_CONTENT);

    assert!(!is_online(&state, &alice.public_key()));
    // Alices Sender ist weg: Ihre Verbindung beendet sich
    assert!(alice_inbox.recv().await.is_none());

    // Bob bekommt eine Liste ohne Alice
    let lists = drain(&mut bob_inbox);
    assert_eq!(lists.len(), 1);
    assert_eq!(lists[0]["users"].as_array().unwrap().len(), 1);
    assert_eq!(lists[0]["users"][0]["nickname"], "bob");
}

#[tokio::test]
async fn shares_the_limit_with_registration() {
    let state = test_state();
    let alice = TestUser::new(1, "alice");
    alice.insert_into(&state);

    for _ in 0..5 {
        assert!(state.register_limiter.try_acquire(address(1).ip()));
    }

    assert_eq!(send(&state, request(&alice)).await, StatusCode::TOO_MANY_REQUESTS);
    assert!(is_registered(&state, &alice.public_key()));
}
