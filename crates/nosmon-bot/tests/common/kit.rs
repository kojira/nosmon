//! Synchronous test kit: a `Bot` driven by direct calls (no relay), with a
//! jumpable clock and a Blossom stub that refuses and counts every upload.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use nosmon_bot::bot::{Bot, Output};
use nosmon_bot::clock::{wall_now, ScaledClock};
use nosmon_bot::config::Config;
use nosmon_bot::db::Db;
use nosmon_bot::secrets::Secrets;
use nosmon_core::clock::{Clock, DAY, MINUTE};
use nosmon_core::topic::{KeywordScorer, TopicScorer};
use nostr_sdk::prelude::*;

static NONCE: AtomicUsize = AtomicUsize::new(0);

/// Blossom stub: answers 500 to everything; returns (url, attempts).
pub fn failing_blossom() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            h.fetch_add(1, Ordering::SeqCst);
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let _ = s.write_all(b"HTTP/1.1 500 Internal Server Error\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        }
    });
    (url, hits)
}

pub fn config(dir: &Path, lab: &str, blossom: &str, extra: &str) -> Config {
    Config::parse(&format!(
        r#"
relays = ["ws://127.0.0.1:1"]
data_dir = "{d}"
key_file = "{d}/keys.toml"
blossom_url = "{blossom}"
embed_url = "http://127.0.0.1:9"
lab_room = "{lab}"
state_relays = []
{zap}
{extra}
"#,
        d = dir.display(),
        zap = if extra.contains("seed_zap_sats") {
            ""
        } else {
            "seed_zap_sats = 0"
        }
    ))
    .unwrap()
}

pub struct Kit {
    pub bot: Bot,
    pub secrets: String,
    pub blossom: String,
    pub clock: Arc<ScaledClock>,
    pub lab: String,
    pub uploads: Arc<AtomicUsize>,
    pub out: Vec<Output>,
    pub dir: tempfile::TempDir,
}

impl Kit {
    pub fn new() -> Kit {
        Kit::with(Box::new(KeywordScorer))
    }

    pub fn with(scorer: Box<dyn TopicScorer + Send>) -> Kit {
        let (blossom, uploads) = failing_blossom();
        Kit::build(scorer, blossom, uploads)
    }

    /// A kit uploading to `blossom` (the mock from `mock_http`).
    pub fn with_blossom(blossom: &str) -> Kit {
        let uploads = Arc::new(AtomicUsize::new(0));
        Kit::build(Box::new(KeywordScorer), blossom.to_owned(), uploads)
    }

    fn build(
        scorer: Box<dyn TopicScorer + Send>,
        blossom: String,
        uploads: Arc<AtomicUsize>,
    ) -> Kit {
        let dir = tempfile::tempdir().unwrap();
        let lab = hex::encode(Keys::generate().public_key().to_bytes());
        let config = config(dir.path(), &lab, &blossom, "");
        let clock = Arc::new(ScaledClock::new(1.0));
        let db = Db::open(&config.db_path()).unwrap();
        let secrets = Secrets::generate().to_toml();
        let keys = Secrets::parse(&secrets).unwrap();
        let bot = Bot::new(config, keys, db, clock.clone(), scorer).unwrap();
        Kit {
            bot,
            secrets,
            blossom,
            clock,
            lab,
            uploads,
            out: Vec::new(),
            dir,
        }
    }

    /// Drops the bot and opens a new one on the same database, starting at
    /// game time `at` (a restart after downtime).
    pub fn reopen(&mut self, at: u64) {
        let config = config(self.dir.path(), &self.lab, &self.blossom, "");
        let db = Db::open(&config.db_path()).unwrap();
        self.clock = Arc::new(ScaledClock::starting_at(at, 1.0));
        let secrets = Secrets::parse(&self.secrets).unwrap();
        let fresh = Bot::new(
            config,
            secrets,
            db,
            self.clock.clone(),
            Box::new(KeywordScorer),
        );
        self.bot = fresh.unwrap();
        self.out.clear();
    }

    pub fn now(&self) -> u64 {
        self.clock.now()
    }

    /// An account the bot has known for 8 days.
    pub fn old_user(&self) -> Keys {
        let k = Keys::generate();
        let at = self.now() - 8 * DAY;
        self.bot
            .db
            .note_account(&k.public_key().to_hex(), at)
            .unwrap();
        k
    }

    /// Handles `e` and waits until every reply has gone out.
    pub fn feed(&mut self, e: &Event) {
        self.feed_now(e);
        self.settle();
    }

    /// Handles `e`; replies waiting for a picture are not waited for.
    pub fn feed_now(&mut self, e: &Event) {
        self.bot.handle_event(e).unwrap();
        let out = self.bot.drain();
        self.out.extend(out);
    }

    /// Drains until no reply waits for its picture.
    pub fn settle(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while self.bot.picture_replies_pending() > 0 {
            assert!(Instant::now() < deadline, "replies never settled");
            std::thread::sleep(Duration::from_millis(20));
            let out = self.bot.drain();
            self.out.extend(out);
        }
    }

    pub fn room(&mut self, owner: &Keys) -> String {
        let e = EventBuilder::new(Kind::ChannelCreation, "{\"name\":\"r\"}")
            .tag(Tag::custom("nonce", [nonce()]))
            .finalize(owner)
            .unwrap();
        self.feed(&e);
        e.id.to_hex()
    }

    /// kind 42 in `room` with `created_at` = wall time + `skew`.
    pub fn message(who: &Keys, room: &str, text: &str, skew: i64) -> Event {
        let at = (wall_now() as i64 + skew) as u64;
        EventBuilder::new(Kind::ChannelMessage, text)
            .tag(Tag::custom("e", [room, "wss://hint.example", "root"]))
            .tag(Tag::custom("nonce", [nonce()]))
            .custom_created_at(Timestamp::from_secs(at))
            .finalize(who)
            .unwrap()
    }

    pub fn say(&mut self, who: &Keys, room: &str, text: &str) -> Event {
        let e = Kit::message(who, room, text, 0);
        self.feed(&e);
        e
    }

    /// Mentions `to` with `cmd`; returns the texts posted in reply.
    pub fn tell(&mut self, who: &Keys, room: &str, to: &PublicKey, cmd: &str) -> Vec<String> {
        let id = self.tell_event(who, room, to, cmd);
        self.replies_to(&id)
    }

    /// Mentions `to` with `cmd`; returns the reply events.
    pub fn tell_replies(
        &mut self,
        who: &Keys,
        room: &str,
        to: &PublicKey,
        cmd: &str,
    ) -> Vec<Event> {
        let id = self.tell_event(who, room, to, cmd);
        self.posts()
            .into_iter()
            .filter(|e| e.tags.iter().any(|t| t.as_slice().get(1) == Some(&id)))
            .cloned()
            .collect()
    }

    fn tell_event(&mut self, who: &Keys, room: &str, to: &PublicKey, cmd: &str) -> String {
        let e = Kit::mention(who, room, to, cmd);
        self.feed(&e);
        e.id.to_hex()
    }

    /// kind 42 in `room` mentioning `to` with `cmd`.
    pub fn mention(who: &Keys, room: &str, to: &PublicKey, cmd: &str) -> Event {
        let text = format!("nostr:{} {cmd}", to.to_bech32().unwrap());
        EventBuilder::new(Kind::ChannelMessage, text)
            .tag(Tag::custom("e", [room, "", "root"]))
            .tag(Tag::public_key(*to))
            .tag(Tag::custom("nonce", [nonce()]))
            .finalize(who)
            .unwrap()
    }

    pub fn replies_to(&self, id: &str) -> Vec<String> {
        self.posts()
            .into_iter()
            .filter(|e| {
                e.tags
                    .iter()
                    .any(|t| t.as_slice().get(1) == Some(&id.to_owned()))
            })
            .map(|e| e.content.clone())
            .collect()
    }

    /// Every kind 42 the bot produced so far.
    pub fn posts(&self) -> Vec<&Event> {
        self.events()
            .filter(|e| e.kind == Kind::ChannelMessage)
            .collect()
    }

    pub fn events(&self) -> impl Iterator<Item = &Event> {
        self.out.iter().filter_map(|o| match o {
            Output::Publish(e) | Output::PublishAlso(e, _) => Some(e.as_ref()),
            Output::Watch { .. } => None,
        })
    }

    /// Jumps the clock and ticks once.
    pub fn advance(&mut self, secs: u64) {
        self.clock.advance(secs);
        self.bot.tick().unwrap();
        let out = self.bot.drain();
        self.out.extend(out);
        self.settle();
    }

    /// Seeds `room` (3 messages by an old owner), names it and draws: the
    /// egg is born. Returns the monster id.
    pub fn hatch(&mut self, room: &str, name: &str) -> String {
        let owner = self.old_user();
        for i in 0..3 {
            self.say(&owner, room, &format!("やあ {i}"));
        }
        let doctor = self.bot.doctor.public_key();
        self.tell(&owner, room, &doctor, "たねまき");
        self.tell(&owner, room, &doctor, &format!("なづけ {name}"));
        self.advance(11 * MINUTE);
        self.say(&owner, room, "きまるかな");
        self.advance(4 * MINUTE);
        self.bot
            .world
            .monsters
            .values()
            .find(|e| e.monster.home == room && e.monster.name == name)
            .map(|e| e.monster.id.clone())
            .expect("born")
    }

    pub fn monster_pk(&self, id: &str) -> PublicKey {
        self.bot.monster_keys(id).public_key()
    }
}

fn nonce() -> String {
    NONCE.fetch_add(1, Ordering::SeqCst).to_string()
}
