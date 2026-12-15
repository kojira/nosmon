//! Synchronous game loop: takes Nostr events and ticks, appends to the log,
//! and returns signed events to publish. Runs on its own thread; network
//! I/O to relays lives in `run`.

mod doctor;
mod incoming;
mod monster_cmd;
mod publish;
mod ticker;

pub use incoming::{channel_of, mentions};

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use anyhow::Result;
use nosmon_core::clock::{Clock, Timestamp, DAY};
use nosmon_core::room::{Room, LIVELY_WINDOW};
use nosmon_core::topic::{TopicLimiter, TopicScorer};
use nostr_sdk::prelude::{Event, Keys, PublicKey};

use crate::blossom::BlossomClient;
use crate::clock::ScaledClock;
use crate::config::Config;
use crate::db::Db;
use crate::entry::Entry;
use crate::keys::monster_keys;
use crate::ratelimit::{CommandLimiter, OncePerMinute};
use crate::secrets::Secrets;
use crate::world::World;

pub const ACCOUNT_MIN_AGE: u64 = 7 * DAY;

/// What the bot asks the network layer to do.
#[derive(Debug, Clone)]
pub enum Output {
    Publish(Box<Event>),
    /// Watch these rooms (kind 42/41/40) and mentions of these pubkeys.
    Watch {
        rooms: Vec<String>,
        pubkeys: Vec<PublicKey>,
    },
}

pub struct Bot {
    pub config: Config,
    pub doctor: Keys,
    master: [u8; 32],
    pub db: Db,
    pub world: World,
    pub clock: Arc<ScaledClock>,
    scorer: Box<dyn TopicScorer + Send>,
    topic_limiter: TopicLimiter,
    limiter: CommandLimiter,
    help_once: OncePerMinute,
    blossom: BlossomClient,
    blocklist: BTreeSet<String>,
    /// Monster pubkey → monster id.
    monster_by_pk: HashMap<PublicKey, String>,
    /// Monster id → look key of the last uploaded picture.
    looks: HashMap<String, String>,
    /// Monster id → game time of the last state event.
    last_state_at: BTreeMap<String, Timestamp>,
    last_watch: Option<(Vec<String>, Vec<PublicKey>)>,
    out: Vec<Output>,
}

impl Bot {
    pub fn new(
        config: Config,
        secrets: Secrets,
        db: Db,
        clock: Arc<ScaledClock>,
        scorer: Box<dyn TopicScorer + Send>,
    ) -> Result<Self> {
        let world = World::replay(&db.entries()?);
        let blocklist = config.blocklist().into_iter().collect();
        let mut bot = Bot {
            limiter: CommandLimiter::new(config.commands_per_minute),
            blossom: BlossomClient::new(&config.blossom_url),
            config,
            doctor: secrets.doctor,
            master: secrets.master_seed,
            db,
            world,
            clock,
            scorer,
            topic_limiter: TopicLimiter::default(),
            help_once: OncePerMinute::default(),
            blocklist,
            monster_by_pk: HashMap::new(),
            looks: HashMap::new(),
            last_state_at: BTreeMap::new(),
            last_watch: None,
            out: Vec::new(),
        };
        let now = bot.now();
        // Time while the bot was stopped is not counted.
        for entry in bot.world.monsters.values_mut() {
            entry.monster.resume(now);
        }
        let ids: Vec<String> = bot.world.monsters.keys().cloned().collect();
        for id in ids {
            bot.register_monster(&id);
        }
        Ok(bot)
    }

    pub fn now(&self) -> Timestamp {
        self.clock.now()
    }

    /// Takes everything produced since the last call.
    pub fn drain(&mut self) -> Vec<Output> {
        self.refresh_watch();
        std::mem::take(&mut self.out)
    }

    pub fn monster_keys(&self, id: &str) -> Keys {
        monster_keys(&self.master, id)
    }

    fn register_monster(&mut self, id: &str) {
        let pk = self.monster_keys(id).public_key();
        self.monster_by_pk.insert(pk, id.to_owned());
    }

    pub fn monster_id_by_pubkey(&self, pk: &PublicKey) -> Option<&String> {
        self.monster_by_pk.get(pk)
    }

    pub fn is_bot(&self, pk: &PublicKey) -> bool {
        *pk == self.doctor.public_key() || self.monster_by_pk.contains_key(pk)
    }

    /// Appends to the log and applies to the world.
    fn record(&mut self, entry: Entry) -> Result<()> {
        self.db.append(self.now(), &entry)?;
        self.world.apply(&entry);
        Ok(())
    }

    /// Room is ignored entirely (curator blocklist or stopped by creator).
    pub fn room_blocked(&self, room: &str) -> bool {
        self.blocklist.contains(room) || self.world.stopped.contains(room)
    }

    /// Account known for at least 7 days.
    fn account_old_enough(&self, pk: &str, now: Timestamp) -> bool {
        self.db
            .first_seen(pk)
            .ok()
            .flatten()
            .is_some_and(|t| t + ACCOUNT_MIN_AGE <= now)
    }

    /// Recent speech of `room` as a core `Room` (only who and when).
    fn core_room(&self, room: &str, now: Timestamp) -> Room {
        let mut r = Room::new(room);
        let since = now.saturating_sub(LIVELY_WINDOW);
        for (pk, at) in self.db.recent_speech(room, since).unwrap_or_default() {
            r.record(&pk, at);
        }
        r.last_message_at = self.db.last_speech_at(room).ok().flatten();
        r
    }

    /// Who counts toward liveliness: old accounts that spoke in the room before.
    fn counts_fn(&self, room: &str, now: Timestamp) -> impl Fn(&str) -> bool + '_ {
        let room = room.to_owned();
        move |pk: &str| {
            self.account_old_enough(pk, now) && self.db.speech_count(&room, pk, 0).unwrap_or(0) > 0
        }
    }

    fn spoke_recently(&self, room: &str, pk: &str, now: Timestamp) -> bool {
        let since = now.saturating_sub(ACCOUNT_MIN_AGE);
        self.db.speech_count(room, pk, since).unwrap_or(0) > 0
    }

    fn refresh_watch(&mut self) {
        let mut rooms: Vec<String> = self.world.watched_rooms().into_iter().collect();
        rooms.push(self.config.lab_room.clone());
        rooms.sort();
        rooms.dedup();
        rooms.retain(|r| !self.room_blocked(r));
        let mut pubkeys: Vec<PublicKey> = self.monster_by_pk.keys().copied().collect();
        pubkeys.push(self.doctor.public_key());
        pubkeys.sort();
        let next = (rooms, pubkeys);
        if self.last_watch.as_ref() != Some(&next) {
            self.out.push(Output::Watch {
                rooms: next.0.clone(),
                pubkeys: next.1.clone(),
            });
            self.last_watch = Some(next);
        }
    }

    /// Account activity reported by the network layer (oldest event seen).
    pub fn account_seen(&mut self, pk: &PublicKey, wall: Timestamp) {
        let at = self.clock.game_time_of(wall);
        let _ = self.db.note_account(&pk.to_hex(), at);
    }
}
