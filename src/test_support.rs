// Hilfen für die Tests: Server-Zustand mit Datenbank im Arbeitsspeicher,
// Nutzer mit Schlüsseln und verbundene Clients, deren Posteingang man lesen kann.

use crate::functions::{database::setup_database, rate_limiter::IpRateLimiter};
use crate::models::protocol::{ServerMessage, REGISTER_CONTEXT, UNREGISTER_CONTEXT};
use crate::state::{AppState, OnlineUser};
use ed25519_dalek::{Signer, SigningKey};
use rusqlite::Connection;
use serde_json::Value;
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::{atomic::AtomicUsize, Arc, Mutex},
};
use tokio::sync::{mpsc, watch};

pub fn test_state() -> Arc<AppState> {
    Arc::new(AppState {
        db: Mutex::new(setup_database(Connection::open_in_memory().unwrap()).unwrap()),
        online: Mutex::new(HashMap::new()),
        // Dieselben Werte wie in main.rs
        register_limiter: IpRateLimiter::new(5, 1.0 / 60.0),
        connect_limiter: IpRateLimiter::new(10, 1.0 / 5.0),
        trusted_proxies: Vec::new(),
        active_connections: AtomicUsize::new(0),
        shutdown: watch::Sender::new(false),
    })
}

pub fn address(last_octet: u8) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, last_octet)), 50000)
}

pub struct TestUser {
    pub key: SigningKey,
    pub nickname: String,
}

impl TestUser {
    pub fn new(seed: u8, nickname: &str) -> Self {
        Self {
            key: SigningKey::from_bytes(&[seed; 32]),
            nickname: nickname.to_string(),
        }
    }

    pub fn public_key(&self) -> String {
        hex::encode(self.key.verifying_key().as_bytes())
    }

    // Signatur über Kontext + Public Key + Daten, wie der Client sie erzeugt
    pub fn sign(&self, context: &[u8], data: &[u8]) -> String {
        let message = [context, self.key.verifying_key().as_bytes().as_slice(), data].concat();

        hex::encode(self.key.sign(&message).to_bytes())
    }

    pub fn register_signature(&self) -> String {
        self.sign(REGISTER_CONTEXT, self.nickname.as_bytes())
    }

    pub fn unregister_signature(&self) -> String {
        self.sign(UNREGISTER_CONTEXT, &[])
    }

    // Direkt in die Datenbank eintragen
    pub fn insert_into(&self, state: &AppState) {
        state
            .db
            .lock()
            .unwrap()
            .execute(
                "INSERT INTO users (public_key, nickname) VALUES (?1, ?2)",
                (self.public_key(), &self.nickname),
            )
            .unwrap();
    }

    // Als verbunden eintragen. Über den Receiver liest der Test, was der
    // Server an diesen Client schickt.
    pub fn connect(&self, state: &AppState, connection_id: u64, capacity: usize) -> mpsc::Receiver<ServerMessage> {
        let (sender, receiver) = mpsc::channel(capacity);

        state.online.lock().unwrap().insert(
            self.public_key(),
            OnlineUser {
                nickname: self.nickname.clone(),
                connection_id,
                sender,
            },
        );

        receiver
    }
}

pub fn is_registered(state: &AppState, public_key: &str) -> bool {
    state
        .db
        .lock()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM users WHERE public_key = ?1", [public_key], |row| {
            row.get::<_, i64>(0)
        })
        .unwrap()
        == 1
}

pub fn is_online(state: &AppState, public_key: &str) -> bool {
    state.online.lock().unwrap().contains_key(public_key)
}

// Alle Nachrichten im Posteingang, als JSON (so wie sie über den WebSocket gehen)
pub fn drain(receiver: &mut mpsc::Receiver<ServerMessage>) -> Vec<Value> {
    let mut messages = Vec::new();

    while let Ok(message) = receiver.try_recv() {
        messages.push(serde_json::to_value(&message).unwrap());
    }

    messages
}
