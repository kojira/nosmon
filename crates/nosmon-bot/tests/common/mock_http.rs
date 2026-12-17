//! Local mock services on 127.0.0.1: embedding service and Blossom.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use base64::Engine as _;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// Deterministic fake embedding over 12 axes (one per element). Example
/// sentences from topics.toml are one-hot on their element; other text gets
/// an axis per matching keyword, plus a small shared component.
pub fn fake_vector(text: &str) -> Vec<f32> {
    use nosmon_art::Element;
    let mut v = vec![0.02f32; Element::COUNT];
    for (e, examples) in nosmon_bot::topic::topic_examples() {
        if examples.iter().any(|x| x == text) {
            v[e.index()] = 1.0;
            return v;
        }
    }
    let keywords: [(Element, &[&str]); 3] = [
        (Element::Water, &["雨", "海", "川"]),
        (Element::Fire, &["暑", "火", "焼"]),
        (Element::Robo, &["コード", "Rust", "AI"]),
    ];
    for (e, words) in keywords {
        v[e.index()] += words.iter().filter(|w| text.contains(*w)).count() as f32;
    }
    v
}

async fn embed(Json(body): Json<Value>) -> Json<Value> {
    let texts = body["texts"].as_array().cloned().unwrap_or_default();
    let vectors: Vec<Vec<f32>> = texts
        .iter()
        .map(|t| fake_vector(t.as_str().unwrap_or("")))
        .collect();
    Json(json!({ "vectors": vectors }))
}

async fn serve(router: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    format!("http://{addr}")
}

/// Starts the mock embedding service; returns its base URL.
pub async fn start_embed() -> String {
    serve(Router::new().route("/embed", post(embed))).await
}

#[derive(Default)]
pub struct BlossomStore {
    pub blobs: HashMap<String, Vec<u8>>,
    pub uploads: usize,
    pub uploaders: Vec<String>,
    /// Upload requests received (counted before `delay`).
    pub attempts: usize,
    /// Each upload answers after this long.
    pub delay: std::time::Duration,
}

pub type SharedStore = Arc<Mutex<BlossomStore>>;

fn check_auth(headers: &HeaderMap, hash: &str) -> Result<String, StatusCode> {
    let raw = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Nostr "))
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let json = base64::engine::general_purpose::STANDARD
        .decode(raw)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    let event: nostr_sdk::prelude::Event =
        serde_json::from_slice(&json).map_err(|_| StatusCode::UNAUTHORIZED)?;
    event.verify().map_err(|_| StatusCode::UNAUTHORIZED)?;
    let tag = |k: &str| {
        event
            .tags
            .iter()
            .find(|t| t.kind() == k)
            .and_then(|t| t.content().map(str::to_owned))
    };
    let ok = event.kind.as_u16() == 24242
        && tag("t").as_deref() == Some("upload")
        && tag("x").as_deref() == Some(hash);
    if !ok {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(event.pubkey.to_hex())
}

async fn upload(
    State((store, base)): State<(SharedStore, Arc<Mutex<String>>)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, StatusCode> {
    let delay = {
        let mut s = store.lock().unwrap();
        s.attempts += 1;
        s.delay
    };
    tokio::time::sleep(delay).await;
    let hash = hex::encode(Sha256::digest(&body));
    let who = check_auth(&headers, &hash)?;
    let mut s = store.lock().unwrap();
    s.uploads += 1;
    s.uploaders.push(who);
    s.blobs.insert(hash.clone(), body.to_vec());
    let url = format!("{}/{hash}.png", base.lock().unwrap());
    Ok(Json(
        json!({ "url": url, "sha256": hash, "size": body.len(), "type": "image/png" }),
    ))
}

async fn fetch(
    State((store, _)): State<(SharedStore, Arc<Mutex<String>>)>,
    Path(name): Path<String>,
) -> Result<Vec<u8>, StatusCode> {
    let hash = name.trim_end_matches(".png");
    store
        .lock()
        .unwrap()
        .blobs
        .get(hash)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)
}

/// Starts a dummy Blossom server; returns (base URL, store).
pub async fn start_blossom() -> (String, SharedStore) {
    let store = SharedStore::default();
    let base = Arc::new(Mutex::new(String::new()));
    let router = Router::new()
        .route("/upload", put(upload))
        .route("/{name}", get(fetch))
        .with_state((store.clone(), base.clone()));
    let url = serve(router).await;
    *base.lock().unwrap() = url.clone();
    (url, store)
}
