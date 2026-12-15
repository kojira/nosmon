//! Bot settings read from a TOML file. Secrets live in a separate key file.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

pub const DEFAULT_DOCTOR_NAME: &str = "のすのす博士";

/// Addressable kind of the nosmon state event. 30831 was checked against the
/// nostr-protocol/nips README and registry-of-kinds and is unused.
pub const STATE_KIND: u16 = 30831;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Relay URLs (ws:// or wss://).
    pub relays: Vec<String>,
    /// SQLite database and other state.
    pub data_dir: PathBuf,
    /// Path to the key file (permission 600).
    pub key_file: PathBuf,
    /// Game seconds per real second. 1.0 in production; large in tests.
    #[serde(default = "one")]
    pub time_scale: f64,
    /// Blossom server base URL, e.g. https://blossom.example.
    pub blossom_url: String,
    /// Embedding service base URL (POST {url}/embed).
    pub embed_url: String,
    /// kind 40 event id (hex) of the lab room.
    pub lab_room: String,
    #[serde(default = "doctor_name")]
    pub doctor_name: String,
    /// Lightning address shown on the doctor's profile (zaps go there).
    #[serde(default)]
    pub doctor_lud16: Option<String>,
    /// Sats to zap to the doctor's reply to start seeding. 0 = no zap;
    /// seeding then needs 3 messages in the room in the last 7 days.
    #[serde(default = "twenty_one")]
    pub seed_zap_sats: u64,
    /// Optional file with banned room ids, one per line (# comments).
    #[serde(default)]
    pub blocklist_file: Option<PathBuf>,
    #[serde(default)]
    pub topic: TopicConfig,
    /// Commands one person may send per real minute.
    #[serde(default = "five")]
    pub commands_per_minute: u32,
    /// Extra relays that also get the state event (design §9).
    #[serde(default = "state_relays")]
    pub state_relays: Vec<String>,
    /// Rooms whose first history import may vouch for account age by
    /// `created_at` during the bootstrap period. Empty = the lab only.
    #[serde(default)]
    pub bootstrap_rooms: Vec<String>,
    /// Length of the bootstrap period from the database creation, in days.
    #[serde(default = "seven")]
    pub bootstrap_days: u64,
    /// Room relay hints kept in total (each is a relay the bot connects to).
    #[serde(default = "thirty_two")]
    pub relay_hints_max: u32,
}

/// Thresholds for the embedding topic scorer.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TopicConfig {
    /// Best similarity must exceed this.
    #[serde(default = "threshold")]
    pub threshold: f32,
    /// Best minus second best must be at least this.
    #[serde(default = "margin")]
    pub margin: f32,
}

impl Default for TopicConfig {
    fn default() -> Self {
        TopicConfig {
            threshold: threshold(),
            margin: margin(),
        }
    }
}

fn one() -> f64 {
    1.0
}
fn five() -> u32 {
    5
}
fn seven() -> u64 {
    7
}
fn twenty_one() -> u64 {
    21
}
fn thirty_two() -> u32 {
    32
}
fn state_relays() -> Vec<String> {
    vec![
        "wss://x.kojira.io".into(),
        "wss://r.kojira.io".into(),
        "wss://n.kojira.io".into(),
        "wss://yabu.me".into(),
    ]
}
fn threshold() -> f32 {
    0.45
}
fn margin() -> f32 {
    0.03
}
fn doctor_name() -> String {
    DEFAULT_DOCTOR_NAME.to_owned()
}

impl Config {
    pub fn parse(text: &str) -> Result<Self> {
        let c: Config = toml::from_str(text).context("invalid config")?;
        c.validate()?;
        Ok(c)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let c = Self::load_unchecked(path)?;
        c.validate()?;
        Ok(c)
    }

    /// Reads the config without checking it (for `setup`, which runs
    /// before the lab room exists).
    pub fn load_unchecked(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read config {}", path.display()))?;
        toml::from_str(&text).context("invalid config")
    }

    fn validate(&self) -> Result<()> {
        anyhow::ensure!(!self.relays.is_empty(), "config: relays is empty");
        anyhow::ensure!(
            self.time_scale.is_finite() && self.time_scale > 0.0,
            "config: time_scale must be > 0"
        );
        anyhow::ensure!(
            self.lab_room.len() == 64 && hex::decode(&self.lab_room).is_ok(),
            "config: lab_room must be a 64-char hex event id"
        );
        Ok(())
    }

    /// Rooms trusted during the bootstrap period.
    pub fn bootstrap_room_list(&self) -> Vec<String> {
        if self.bootstrap_rooms.is_empty() {
            vec![self.lab_room.clone()]
        } else {
            self.bootstrap_rooms.clone()
        }
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("nosmon.sqlite3")
    }

    /// Banned room ids from `blocklist_file` (missing file = empty list).
    pub fn blocklist(&self) -> Vec<String> {
        let Some(path) = &self.blocklist_file else {
            return Vec::new();
        };
        std::fs::read_to_string(path)
            .map(|t| parse_blocklist(&t))
            .unwrap_or_default()
    }
}

pub fn parse_blocklist(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}
