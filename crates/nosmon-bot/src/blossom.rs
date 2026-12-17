//! Blossom upload (BUD-02 `PUT /upload` with a kind 24242 authorization).

use std::time::Duration;

use anyhow::{Context, Result};
use base64::Engine as _;
use nostr_sdk::prelude::{EventBuilder, FinalizeEvent, Keys, Kind, Tag, Timestamp};
use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const AUTH_KIND: u16 = 24242;
const AUTH_TTL: u64 = 300;

#[derive(Debug, Clone, Deserialize)]
pub struct BlobDescriptor {
    pub url: String,
    pub sha256: String,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// `Authorization: Nostr <base64(event)>` for an upload of `sha256`.
pub fn upload_auth(keys: &Keys, sha256: &str, now: u64) -> Result<String> {
    let event = EventBuilder::new(Kind::Custom(AUTH_KIND), "Upload nosmon picture")
        .tag(Tag::custom("t", ["upload"]))
        .tag(Tag::custom("x", [sha256]))
        .tag(Tag::expiration(Timestamp::from_secs(now + AUTH_TTL)))
        .custom_created_at(Timestamp::from_secs(now))
        .finalize(keys)
        .context("cannot sign blossom auth")?;
    let json = serde_json::to_string(&event)?;
    Ok(format!(
        "Nostr {}",
        base64::engine::general_purpose::STANDARD.encode(json)
    ))
}

#[derive(Clone)]
pub struct BlossomClient {
    base: String,
    agent: ureq::Agent,
}

impl BlossomClient {
    pub fn new(base: &str) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .build()
            .new_agent();
        BlossomClient {
            base: base.trim_end_matches('/').to_owned(),
            agent,
        }
    }

    /// Uploads a PNG signed by `keys`. `now` is wall time.
    pub fn upload_png(&self, keys: &Keys, png: &[u8], now: u64) -> Result<BlobDescriptor> {
        self.upload_png_within(keys, png, now, None)
    }

    /// Like [`BlossomClient::upload_png`], giving up after `timeout` instead
    /// of the client's 30 seconds when set.
    pub fn upload_png_within(
        &self,
        keys: &Keys,
        png: &[u8],
        now: u64,
        timeout: Option<Duration>,
    ) -> Result<BlobDescriptor> {
        let hash = sha256_hex(png);
        let auth = upload_auth(keys, &hash, now)?;
        let mut req = self.agent.put(format!("{}/upload", self.base));
        if let Some(t) = timeout {
            req = req.config().timeout_global(Some(t)).build();
        }
        let desc: BlobDescriptor = req
            .header("Authorization", &auth)
            .header("Content-Type", "image/png")
            .header("X-SHA-256", &hash)
            .send(png)
            .context("blossom upload failed")?
            .body_mut()
            .read_json()
            .context("blossom returned bad JSON")?;
        anyhow::ensure!(
            desc.sha256 == hash,
            "blossom stored a different hash ({} != {hash})",
            desc.sha256
        );
        Ok(desc)
    }
}
