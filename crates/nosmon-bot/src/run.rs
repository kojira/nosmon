//! Network layer: relay connection, subscriptions, the tick timer.

use std::collections::{BTreeSet, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::Result;
use nostr_sdk::prelude::*;
use tokio::sync::watch;

use crate::bot::{Bot, Output};
use crate::clock::{wall_now, ScaledClock};
use crate::config::Config;
use crate::db::Db;
use crate::secrets::Secrets;
use crate::topic::HybridScorer;

const FETCH_TIMEOUT: Duration = Duration::from_secs(5);
const HISTORY_SECS: u64 = 7 * 24 * 3600;
const SUB_ID: &str = "nosmon";
/// Live subscriptions start this far back; history fetches end here, so a
/// message is either history (only counted) or live (answered), never both.
const LIVE_BACK: u64 = 600;

pub type SharedBot = Arc<Mutex<Bot>>;

/// Production entry: open everything from the config and serve until Ctrl-C.
pub async fn run(config: Config, secrets: Secrets) -> Result<()> {
    let db = Db::open(&config.db_path())?;
    let clock = Arc::new(ScaledClock::new(config.time_scale));
    let (url, topic) = (config.embed_url.clone(), config.topic);
    let scorer = tokio::task::spawn_blocking(move || HybridScorer::connect(&url, topic)).await?;
    let bot = Bot::new(config, secrets, db, clock, Box::new(scorer))?;
    let shared = Arc::new(Mutex::new(bot));
    let (stop_tx, stop_rx) = watch::channel(false);
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        let _ = stop_tx.send(true);
    });
    serve(shared, Duration::from_secs(60), stop_rx).await
}

/// Runs `f` on the bot in a blocking task and returns what it produced.
async fn call<F>(bot: &SharedBot, f: F) -> Result<Vec<Output>>
where
    F: FnOnce(&mut Bot) -> Result<()> + Send + 'static,
{
    let bot = bot.clone();
    tokio::task::spawn_blocking(move || {
        let mut b = bot.lock().expect("bot lock");
        if let Err(e) = f(&mut b) {
            tracing::warn!("bot: {e:#}");
        }
        Ok(b.drain())
    })
    .await?
}

struct Net {
    client: Client,
    introduced: HashSet<String>,
    known_accounts: HashSet<PublicKey>,
}

/// Connects to the configured relays and processes events and ticks until
/// `stop` becomes true. `tick_every` is real time.
pub async fn serve(
    bot: SharedBot,
    tick_every: Duration,
    mut stop: watch::Receiver<bool>,
) -> Result<()> {
    let relays = bot.lock().expect("bot lock").config.relays.clone();
    let client = Client::default();
    for r in &relays {
        client.add_relay(r.as_str()).await?;
    }
    client.connect().await;
    let mut net = Net {
        client,
        introduced: HashSet::new(),
        known_accounts: HashSet::new(),
    };
    let mut notifications = net.client.notifications();
    let first = call(&bot, |_| Ok(())).await?;
    net.apply(&bot, first).await?;
    let mut timer = tokio::time::interval(tick_every);
    let mut last_backup_day = wall_now() / 86_400;
    loop {
        tokio::select! {
            _ = stop.changed() => if *stop.borrow() { break },
            _ = timer.tick() => {
                let out = call(&bot, |b| b.tick()).await?;
                net.apply(&bot, out).await?;
                let day = wall_now() / 86_400;
                if day != last_backup_day {
                    last_backup_day = day;
                    let _ = call(&bot, move |b| b.backup(day)).await;
                }
            }
            n = notifications.next() => {
                let Some(n) = n else { break };
                if let ClientNotification::Event { event, .. } = n {
                    net.incoming(&bot, *event).await?;
                }
            }
        }
    }
    net.client.shutdown().await;
    Ok(())
}

impl Net {
    async fn apply(&mut self, bot: &SharedBot, outputs: Vec<Output>) -> Result<()> {
        for o in outputs {
            match o {
                Output::Publish(e) => {
                    if let Err(err) = self.client.send_event(&e).await {
                        tracing::warn!(kind = e.kind.as_u16(), "publish failed: {err}");
                    }
                }
                Output::Watch { rooms, pubkeys } => {
                    for room in &rooms {
                        self.introduce(bot, room).await?;
                    }
                    self.subscribe(&rooms, &pubkeys).await?;
                }
            }
        }
        Ok(())
    }

    async fn subscribe(&self, rooms: &[String], pubkeys: &[PublicKey]) -> Result<()> {
        let since = Timestamp::from_secs(wall_now().saturating_sub(LIVE_BACK));
        let ids: Vec<EventId> = rooms
            .iter()
            .filter_map(|r| EventId::from_hex(r).ok())
            .collect();
        let mut filters = vec![Filter::new()
            .kind(Kind::ChannelMessage)
            .pubkeys(pubkeys.iter().copied())
            .since(since)];
        if !ids.is_empty() {
            filters.push(
                Filter::new()
                    .kind(Kind::ChannelMessage)
                    .events(ids.iter().copied())
                    .since(since),
            );
            filters.push(
                Filter::new()
                    .kind(Kind::ChannelCreation)
                    .ids(ids.iter().copied()),
            );
            filters.push(Filter::new().kind(Kind::ChannelMetadata).events(ids));
        }
        let id = SubscriptionId::new(SUB_ID);
        let _ = self.client.unsubscribe(&id).await;
        self.client.subscribe(filters).with_id(id).await?;
        Ok(())
    }

    /// First contact with a room: learn its creator and recent speakers.
    async fn introduce(&mut self, bot: &SharedBot, room: &str) -> Result<()> {
        if !self.introduced.insert(room.to_owned()) {
            return Ok(());
        }
        let Ok(id) = EventId::from_hex(room) else {
            return Ok(());
        };
        let since = Timestamp::from_secs(wall_now().saturating_sub(HISTORY_SECS));
        let until = Timestamp::from_secs(wall_now().saturating_sub(LIVE_BACK + 1));
        let filters = vec![
            Filter::new().kind(Kind::ChannelCreation).id(id),
            Filter::new()
                .kind(Kind::ChannelMessage)
                .event(id)
                .since(since)
                .until(until)
                .limit(500),
        ];
        let events = self
            .client
            .fetch_events(filters)
            .timeout(FETCH_TIMEOUT)
            .await?;
        let mut authors = BTreeSet::new();
        for e in &events {
            authors.insert(e.pubkey);
        }
        for pk in authors {
            self.learn_account(bot, pk).await?;
        }
        let list: Vec<Event> = events.into_iter().collect();
        call(bot, move |b| {
            for e in &list {
                if e.kind == Kind::ChannelCreation {
                    b.handle_event(e)?;
                } else {
                    b.handle_history(e)?;
                }
            }
            Ok(())
        })
        .await?;
        Ok(())
    }

    /// Account age: the oldest event we can find quickly (older than 7 days
    /// is all that matters).
    async fn learn_account(&mut self, bot: &SharedBot, pk: PublicKey) -> Result<()> {
        if !self.known_accounts.insert(pk) {
            return Ok(());
        }
        let until = Timestamp::from_secs(wall_now().saturating_sub(HISTORY_SECS));
        let old = self
            .client
            .fetch_events(Filter::new().author(pk).until(until).limit(1))
            .timeout(FETCH_TIMEOUT)
            .await?;
        let first = old
            .iter()
            .map(|e| e.created_at.as_secs())
            .min()
            .unwrap_or_else(wall_now);
        call(bot, move |b| {
            b.account_seen(&pk, first);
            Ok(())
        })
        .await?;
        Ok(())
    }

    async fn incoming(&mut self, bot: &SharedBot, event: Event) -> Result<()> {
        if event.verify().is_err() {
            return Ok(());
        }
        if event.kind == Kind::ChannelMessage {
            if let Some(room) = crate::bot::channel_of(&event) {
                self.introduce(bot, &room).await?;
            }
            self.learn_account(bot, event.pubkey).await?;
        }
        let out = call(bot, move |b| b.handle_event(&event)).await?;
        self.apply(bot, out).await
    }
}
