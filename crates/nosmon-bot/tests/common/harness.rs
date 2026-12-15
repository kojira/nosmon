//! E2E harness: in-process MockRelay, throwaway keys, mock HTTP services,
//! and the bot served over the relay with a fast clock.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nosmon_bot::bot::Bot;
use nosmon_bot::clock::{wall_now, ScaledClock};
use nosmon_bot::config::Config;
use nosmon_bot::db::Db;
use nosmon_bot::run::{serve, SharedBot};
use nosmon_bot::secrets::Secrets;
use nosmon_bot::topic::HybridScorer;
use nostr_sdk::prelude::*;
use tokio::sync::watch;

use super::mock_http::{start_blossom, start_embed, SharedStore};

pub const SCALE: f64 = 100.0;
static NONCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Makes otherwise identical test messages distinct events.
fn nonce() -> Tag {
    let n = NONCE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    Tag::custom("nonce", [n.to_string()])
}
const DAY: u64 = 86_400;

pub struct Harness {
    pub relay: MockRelay,
    pub client: Client,
    pub bot: SharedBot,
    pub clock: Arc<ScaledClock>,
    pub doctor: PublicKey,
    pub lab: String,
    pub blossom: SharedStore,
    pub seen: Arc<Mutex<Vec<Event>>>,
    stop: watch::Sender<bool>,
    _dir: tempfile::TempDir,
}

/// Publishes a signed event and waits for the relay to accept it.
pub async fn publish(client: &Client, e: Event) -> Event {
    client.send_event(&e).await.expect("relay accepts");
    e
}

pub async fn create_room(client: &Client, owner: &Keys, name: &str) -> String {
    let e = EventBuilder::new(Kind::ChannelCreation, format!("{{\"name\":\"{name}\"}}"))
        .finalize(owner)
        .unwrap();
    publish(client, e).await.id.to_hex()
}

/// Plain kind 42 in `room`.
pub async fn say(client: &Client, who: &Keys, room: &str, text: &str) -> Event {
    let e = EventBuilder::new(Kind::ChannelMessage, text)
        .tag(Tag::custom("e", [room, "", "root"]))
        .tag(nonce())
        .finalize(who)
        .unwrap();
    publish(client, e).await
}

/// kind 42 mentioning `to` (NIP-27 text and a p tag).
pub async fn tell(client: &Client, who: &Keys, room: &str, to: &PublicKey, cmd: &str) -> Event {
    let text = format!("nostr:{} {cmd}", to.to_bech32().unwrap());
    let e = EventBuilder::new(Kind::ChannelMessage, text)
        .tag(Tag::custom("e", [room, "", "root"]))
        .tag(Tag::public_key(*to))
        .tag(nonce())
        .finalize(who)
        .unwrap();
    publish(client, e).await
}

impl Harness {
    pub async fn start() -> Harness {
        let relay = MockRelay::run().await.unwrap();
        let url = relay.url().await.to_string();
        assert!(url.starts_with("ws://127.0.0.1") || url.starts_with("ws://localhost"));
        let client = Client::default();
        client.add_relay(url.as_str()).await.unwrap();
        client.connect().and_wait(Duration::from_secs(5)).await;

        let lab_owner = Keys::generate();
        let lab = create_room(&client, &lab_owner, "lab").await;
        let (blossom_url, blossom) = start_blossom().await;
        let embed_url = start_embed().await;
        let dir = tempfile::tempdir().unwrap();
        let config = Config::parse(&format!(
            r#"
relays = ["{url}"]
data_dir = "{data}"
key_file = "{data}/keys.toml"
time_scale = {SCALE}
blossom_url = "{blossom_url}"
embed_url = "{embed_url}"
lab_room = "{lab}"
state_relays = []
seed_zap_sats = 0
"#,
            data = dir.path().display()
        ))
        .unwrap();
        let secrets = Secrets::generate();
        let doctor = secrets.doctor.public_key();
        let clock = Arc::new(ScaledClock::new(SCALE));
        let topic = config.topic;
        let scorer = tokio::task::spawn_blocking(move || HybridScorer::connect(&embed_url, topic))
            .await
            .unwrap();
        assert!(scorer.embed.is_some(), "mock embed service reachable");
        let db = Db::open(&config.db_path()).unwrap();
        let bot = Bot::new(config, secrets, db, clock.clone(), Box::new(scorer)).unwrap();
        let bot: SharedBot = Arc::new(Mutex::new(bot));
        let (stop, stop_rx) = watch::channel(false);
        let b = bot.clone();
        tokio::spawn(async move { serve(b, Duration::from_millis(200), stop_rx).await });

        let seen = Arc::new(Mutex::new(Vec::new()));
        let h = Harness {
            relay,
            client,
            bot,
            clock,
            doctor,
            lab,
            blossom,
            seen,
            stop,
            _dir: dir,
        };
        h.collect_bot_events().await;
        tokio::time::sleep(Duration::from_millis(500)).await;
        h
    }

    /// Collects every kind 0 / 42 / 30831 seen on the relay.
    async fn collect_bot_events(&self) {
        let filter = Filter::new()
            .kinds([Kind::Metadata, Kind::ChannelMessage, Kind::Custom(30831)])
            .since(Timestamp::from_secs(wall_now() - 60));
        self.client.subscribe(filter).await.unwrap();
        let mut n = self.client.notifications();
        let seen = self.seen.clone();
        tokio::spawn(async move {
            while let Some(note) = n.next().await {
                if let ClientNotification::Event { event, .. } = note {
                    seen.lock().unwrap().push(*event);
                }
            }
        });
    }

    /// Waits until an event matching `pred` arrives; returns it.
    pub async fn wait_for<F: Fn(&Event) -> bool>(&self, what: &str, pred: F) -> Event {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(e) = self.seen.lock().unwrap().iter().find(|e| pred(e)) {
                return e.clone();
            }
            assert!(Instant::now() < deadline, "timed out waiting for {what}");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// Waits for a kind 42 from `author` replying to `to` (NIP-10 reply + p).
    pub async fn reply_to(&self, author: &PublicKey, to: &Event) -> Event {
        let id = to.id.to_hex();
        self.wait_for("reply", |e| {
            e.kind == Kind::ChannelMessage
                && e.pubkey == *author
                && e.tags.iter().any(|t| {
                    let s = t.as_slice();
                    s.len() >= 4 && s[0] == "e" && s[1] == id && s[3] == "reply"
                })
                && e.tags.public_keys().any(|p| p == to.pubkey)
        })
        .await
    }

    /// Jumps game time and waits until the bot has ticked every monster
    /// (and any due naming deadline) up to the new time.
    pub async fn advance(&self, secs: u64) {
        self.clock.advance(secs);
        let target = self.bot.lock().unwrap().now();
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            tokio::time::sleep(Duration::from_millis(250)).await;
            let b = self.bot.lock().unwrap();
            let done = b
                .world
                .monsters
                .values()
                .all(|e| e.monster.times.last_tick_at >= target);
            if done {
                break;
            }
            assert!(Instant::now() < deadline, "bot did not tick");
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }

    /// Two users chat 4 messages in `room`, making it lively.
    pub async fn liven(&self, room: &str, a: &Keys, b: &Keys) {
        for (i, who) in [a, b, a, b].into_iter().enumerate() {
            say(&self.client, who, room, &format!("こんにちは {i}")).await;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }

    pub fn monster_id(&self) -> String {
        let b = self.bot.lock().unwrap();
        b.world.monsters.keys().next().cloned().expect("a monster")
    }

    pub fn monster_pk(&self, id: &str) -> PublicKey {
        self.bot.lock().unwrap().monster_keys(id).public_key()
    }

    /// A throwaway user the bot has known for 8 days (written straight to
    /// the account table; the real paths are tested in e2e_accounts).
    pub fn old_user(&self) -> Keys {
        let k = Keys::generate();
        let b = self.bot.lock().unwrap();
        let at = b.now() - 8 * DAY;
        b.db.note_account(&k.public_key().to_hex(), at).unwrap();
        k
    }

    pub fn stop(&self) {
        let _ = self.stop.send(true);
    }
}
