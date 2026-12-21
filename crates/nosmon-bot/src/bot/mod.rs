//! Synchronous game loop: takes Nostr events and ticks, appends to the log,
//! and returns signed events to publish. Runs on its own thread; network
//! I/O to relays lives in `run`.

mod accounts;
mod action_picture;
mod debut;
mod dex;
mod doctor;
mod draw;
mod incoming;
mod lab;
mod lifecycle;
mod monster_cmd;
mod picture_replies;
mod portraits;
mod publish;
mod ticker;
mod topics;
mod zap_seed;

pub use action_picture::{
    action_picture_key, care_action, status_action, with_picture, ActionPicture, ActionUploadRetry,
    ACTION_PICTURE_BUDGET, ACTION_UPLOAD_RETRY_AFTER,
};
pub use incoming::{channel_of, mentions};
pub use picture_replies::REPLY_PICTURE_WAIT;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use anyhow::Result;
use nosmon_core::clock::{Clock, Timestamp, DAY};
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
use crate::topic_queue::{TopicQueue, TOPIC_QUEUE_LEN};
use crate::world::World;
use picture_replies::PictureReplies;
use portraits::PortraitWork;

pub const ACCOUNT_MIN_AGE: u64 = 7 * DAY;

/// What the bot asks the network layer to do.
#[derive(Debug, Clone)]
pub enum Output {
    Publish(Box<Event>),
    /// Publish to the normal relays and also to these extra relays
    /// (state events: room relay hints and the configured state relays).
    PublishAlso(Box<Event>, Vec<String>),
    /// Watch these rooms (kind 42/41/40) and mentions of these pubkeys.
    Watch {
        rooms: Vec<String>,
        pubkeys: Vec<PublicKey>,
    },
}

pub struct Bot {
    pub config: Config,
    pub doctor: Keys,
    /// Holds the master seed; wiped when the bot is dropped.
    secrets: Secrets,
    pub db: Db,
    pub world: World,
    pub clock: Arc<ScaledClock>,
    topics: TopicQueue,
    topic_limiter: TopicLimiter,
    limiter: CommandLimiter,
    help_once: OncePerMinute,
    blossom: BlossomClient,
    blocklist: BTreeSet<String>,
    /// Monster pubkey → monster id.
    monster_by_pk: HashMap<PublicKey, String>,
    /// Monster id → look key of the last uploaded picture.
    looks: HashMap<String, String>,
    /// Monster id → wall time before which no new upload is tried.
    upload_retry_at: HashMap<String, Timestamp>,
    /// When an action picture upload may be tried again after a failure.
    action_upload_retry: ActionUploadRetry,
    /// Replies waiting for their picture's upload.
    picture_replies: PictureReplies,
    /// Portraits being made and waiting.
    portrait_work: PortraitWork,
    /// Game time the database was created (start of the bootstrap period).
    created_at: Timestamp,
    /// Monster id → game time of the last state event.
    last_state_at: BTreeMap<String, Timestamp>,
    last_watch: Option<(Vec<String>, Vec<PublicKey>)>,
    /// Signer of the zap receipts for the doctor's Lightning address.
    zap_provider: Option<PublicKey>,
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
        let created_at = db.meta_once("created_at", clock.now())?;
        let mut bot = Bot {
            limiter: CommandLimiter::new(config.commands_per_minute),
            blossom: BlossomClient::new(&config.blossom_url),
            config,
            doctor: secrets.doctor.clone(),
            secrets,
            db,
            world,
            clock,
            topics: TopicQueue::start(scorer, TOPIC_QUEUE_LEN),
            topic_limiter: TopicLimiter::default(),
            help_once: OncePerMinute::default(),
            blocklist,
            monster_by_pk: HashMap::new(),
            looks: HashMap::new(),
            upload_retry_at: HashMap::new(),
            action_upload_retry: ActionUploadRetry::default(),
            picture_replies: PictureReplies::default(),
            portrait_work: PortraitWork::default(),
            created_at,
            last_state_at: BTreeMap::new(),
            last_watch: None,
            zap_provider: None,
            out: Vec::new(),
        };
        bot.resume_after_downtime()?;
        let ids: Vec<String> = bot.world.monsters.keys().cloned().collect();
        for id in ids {
            bot.register_monster(&id);
        }
        bot.restore_portrait_files();
        Ok(bot)
    }

    pub fn now(&self) -> Timestamp {
        self.clock.now()
    }

    /// Takes everything produced since the last call.
    pub fn drain(&mut self) -> Vec<Output> {
        if let Err(e) = self.drain_topics() {
            tracing::warn!("topic: {e:#}");
        }
        if let Err(e) = self.publish_picture_replies(false) {
            tracing::warn!("picture reply: {e:#}");
        }
        if let Err(e) = self.finish_portraits() {
            tracing::warn!("portrait: {e:#}");
        }
        self.refresh_watch();
        std::mem::take(&mut self.out)
    }

    /// Sets who signs the doctor's zap receipts (from its LNURL endpoint).
    pub fn set_zap_provider(&mut self, provider: Option<PublicKey>) {
        self.zap_provider = provider;
    }

    pub fn monster_keys(&self, id: &str) -> Keys {
        monster_keys(&self.secrets.master_seed, id)
    }

    /// Who posts about the monster in rooms: the monster itself, from egg on.
    /// Its own words are in 「」 at the top; the rest is narration.
    pub fn voice_keys(&self, id: &str) -> Keys {
        self.monster_keys(id)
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

    fn refresh_watch(&mut self) {
        let mut rooms: Vec<String> = self.world.watched_rooms().into_iter().collect();
        rooms.push(self.config.lab_room.clone());
        rooms.extend(self.config.bootstrap_room_list());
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
}
