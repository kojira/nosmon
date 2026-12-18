//! Network layer: relay connection, subscriptions, the tick timer.
//! Errors from relays are logged and the loop goes on.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::Result;
use nostr_sdk::prelude::*;
use tokio::sync::{watch, Semaphore};

use crate::bot::{Bot, Output};
use crate::clock::{wall_now, ScaledClock};
use crate::config::Config;
use crate::db::Db;
use crate::secrets::Secrets;
use crate::topic::HybridScorer;

use crate::intro::{Introduced, INTRO_TASKS};
const SUB_ID: &str = "nosmon";
/// Live subscriptions start this far back. History fetches skip commands
/// (see `Bot::ingest_history`), so commands are only answered live.
const LIVE_BACK: u64 = 3600;

pub type SharedBot = Arc<Mutex<Bot>>;

/// Production entry: open everything from the config and serve until
/// SIGTERM or Ctrl-C.
pub async fn run(config: Config, secrets: Secrets) -> Result<()> {
    let db = Db::open(&config.db_path())?;
    let clock = Arc::new(ScaledClock::resuming(config.time_scale, db.last_log_at()?));
    let (url, topic) = (config.embed_url.clone(), config.topic);
    let scorer = tokio::task::spawn_blocking(move || HybridScorer::connect(&url, topic)).await?;
    let provider = zap_provider(&config).await;
    let mut bot = Bot::new(config, secrets, db, clock, Box::new(scorer))?;
    bot.set_zap_provider(provider);
    bot.set_portrait_maker(crate::portrait::maker_from_env());
    let shared = Arc::new(Mutex::new(bot));
    let (stop_tx, stop_rx) = watch::channel(false);
    tokio::spawn(async move {
        stop_signal().await;
        let _ = stop_tx.send(true);
    });
    serve(shared, Duration::from_secs(60), stop_rx).await
}

/// Signer of the doctor's zap receipts, fetched once at start. Without it
/// (no `doctor_lud16`, or the endpoint fails) seeding by zap is off.
async fn zap_provider(config: &Config) -> Option<PublicKey> {
    if config.seed_zap_sats == 0 {
        return None;
    }
    let Some(lud16) = config.doctor_lud16.clone() else {
        tracing::warn!("seed_zap_sats is set but doctor_lud16 is not: seeding is off");
        return None;
    };
    let fetched =
        tokio::task::spawn_blocking(move || crate::lnurl::fetch_zap_provider(&lud16)).await;
    match fetched {
        Ok(Ok(pk)) => Some(pk),
        Ok(Err(e)) => {
            tracing::warn!("zap provider unavailable, seeding is off: {e:#}");
            None
        }
        Err(e) => {
            tracing::warn!("zap provider task failed, seeding is off: {e}");
            None
        }
    }
}

#[cfg(unix)]
async fn stop_signal() {
    use tokio::signal::unix::{signal, SignalKind};
    let Ok(mut term) = signal(SignalKind::terminate()) else {
        let _ = tokio::signal::ctrl_c().await;
        return;
    };
    tokio::select! {
        _ = term.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
}

#[cfg(not(unix))]
async fn stop_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

/// Runs `f` on the bot in a blocking task and returns what it produced.
pub(crate) async fn call<F>(bot: &SharedBot, f: F) -> Result<Vec<Output>>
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

#[derive(Clone)]
pub(crate) struct Net {
    pub(crate) client: Client,
    pub(crate) introduced: Introduced,
    pub(crate) intro_tasks: Arc<Semaphore>,
    /// Bootstrap rooms: their history import is not limited to the last
    /// 7 days, so long-standing members can count as old accounts.
    pub(crate) bootstrap: Arc<Vec<String>>,
    pub(crate) doctor: PublicKey,
    /// Bot output produced by background introductions.
    pub(crate) out_tx: tokio::sync::mpsc::UnboundedSender<Vec<Output>>,
}

/// Connects to the configured relays and processes events and ticks until
/// `stop` becomes true. `tick_every` is real time. On stop the bot writes
/// every monster's state and the stop time to its log.
pub async fn serve(
    bot: SharedBot,
    tick_every: Duration,
    mut stop: watch::Receiver<bool>,
) -> Result<()> {
    let (relays, bootstrap, doctor) = {
        let b = bot.lock().expect("bot lock");
        (
            b.config.relays.clone(),
            b.config.bootstrap_room_list(),
            b.doctor.public_key(),
        )
    };
    let client = Client::default();
    for r in &relays {
        client.add_relay(r.as_str()).await?;
    }
    client.connect().await;
    let (out_tx, mut out_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut net = Net {
        client,
        introduced: Arc::default(),
        intro_tasks: Arc::new(Semaphore::new(INTRO_TASKS)),
        bootstrap: Arc::new(bootstrap.clone()),
        doctor,
        out_tx,
    };
    let mut notifications = net.client.notifications();
    let (wake_tx, mut wake_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
    bot.lock().expect("bot lock").set_reply_waker(wake_tx);
    for room in bootstrap {
        net.introduce(&bot, &room, None);
    }
    let first = call(&bot, |_| Ok(())).await?;
    net.apply(&bot, first).await;
    let mut timer = tokio::time::interval(tick_every);
    let mut last_backup_day = wall_now() / 86_400;
    loop {
        tokio::select! {
            _ = stop.changed() => if *stop.borrow() { break },
            _ = timer.tick() => {
                let out = call(&bot, |b| b.tick()).await;
                net.apply_result(&bot, out).await;
                let day = wall_now() / 86_400;
                if day != last_backup_day {
                    last_backup_day = day;
                    let _ = call(&bot, move |b| b.backup(day)).await;
                }
            }
            Some(out) = out_rx.recv() => net.apply(&bot, out).await,
            // a reply's picture upload finished: send what is ready
            Some(()) = wake_rx.recv() => net.apply_result(&bot, call(&bot, |_| Ok(())).await).await,
            n = notifications.next() => {
                let Some(n) = n else { break };
                if let ClientNotification::Event { event, .. } = n {
                    net.incoming(&bot, *event).await;
                }
            }
        }
    }
    let out = call(&bot, |b| b.shutdown()).await;
    net.apply_result(&bot, out).await;
    tracing::info!("stopped; state and stop time written to the log");
    net.client.shutdown().await;
    Ok(())
}

impl Net {
    async fn apply_result(&mut self, bot: &SharedBot, out: Result<Vec<Output>>) {
        match out {
            Ok(out) => self.apply(bot, out).await,
            Err(e) => tracing::warn!("bot task failed: {e:#}"),
        }
    }

    async fn apply(&mut self, bot: &SharedBot, outputs: Vec<Output>) {
        for o in outputs {
            match o {
                Output::Publish(e) => {
                    if let Err(err) = self.client.send_event(&e).await {
                        tracing::warn!(kind = e.kind.as_u16(), "publish failed: {err}");
                    }
                }
                Output::PublishAlso(e, extra) => self.publish_also(&e, &extra).await,
                Output::Watch { rooms, pubkeys } => {
                    for room in &rooms {
                        self.introduce(bot, room, None);
                    }
                    if let Err(e) = self.subscribe(&rooms, &pubkeys).await {
                        tracing::warn!("subscribe failed: {e:#}");
                    }
                }
            }
        }
    }

    /// Sends to the normal relays and to `extra` (added write-only).
    async fn publish_also(&self, e: &Event, extra: &[String]) {
        let mut urls: Vec<RelayUrl> = Vec::new();
        let configured = self.client.relays().await;
        for u in extra.iter().filter_map(|u| RelayUrl::parse(u).ok()) {
            if !configured.contains_key(&u) {
                let added = self
                    .client
                    .add_relay(&u)
                    .capabilities(RelayCapabilities::WRITE)
                    .and_connect()
                    .await;
                if let Err(err) = added {
                    tracing::warn!(relay = %u, "cannot add relay: {err}");
                    continue;
                }
            }
            urls.push(u);
        }
        urls.extend(configured.into_keys());
        urls.sort();
        urls.dedup();
        if let Err(err) = self.client.send_event(e).to(urls).await {
            tracing::warn!(kind = e.kind.as_u16(), "publish failed: {err}");
        }
    }
    async fn subscribe(&self, rooms: &[String], pubkeys: &[PublicKey]) -> Result<()> {
        let since = Timestamp::from_secs(wall_now().saturating_sub(LIVE_BACK));
        let ids: Vec<EventId> = rooms
            .iter()
            .filter_map(|r| EventId::from_hex(r).ok())
            .collect();
        let doctor = self.doctor;
        let mut filters = vec![
            Filter::new()
                .kind(Kind::ChannelMessage)
                .pubkeys(pubkeys.iter().copied())
                .since(since),
            // Zap receipts for the doctor (seeding paid by zap).
            Filter::new()
                .kind(Kind::ZapReceipt)
                .pubkey(doctor)
                .since(since),
        ];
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

    async fn incoming(&mut self, bot: &SharedBot, event: Event) {
        if event.verify().is_err() {
            return;
        }
        let room = (event.kind == Kind::ChannelMessage)
            .then(|| crate::bot::channel_of(&event))
            .flatten();
        let event = match room {
            Some(room) => match self.introduce(bot, &room, Some(event)) {
                Some(e) => e,
                None => return,
            },
            None => event,
        };
        let out = call(bot, move |b| b.handle_event(&event)).await;
        self.apply_result(bot, out).await;
    }
}
