//! First contact with a room: its creator and the last 7 days of speech,
//! fetched in the background with a cap on tasks and remembered rooms.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::Result;
use nostr_sdk::prelude::*;

use crate::clock::wall_now;
use crate::run::{call, Net, SharedBot};

const FETCH_TIMEOUT: Duration = Duration::from_secs(5);
const HISTORY_SECS: u64 = 7 * 24 * 3600;
/// Past messages fetched per room on first contact.
const HISTORY_LIMIT: usize = 500;
/// Room introductions running at the same time; more are retried later.
pub const INTRO_TASKS: usize = 4;
/// Rooms remembered as introduced (a full set stops new introductions).
const INTRO_MAX_ROOMS: usize = 10_000;
/// Live events held per room while its history is imported.
const INTRO_HOLD: usize = 100;

/// Room → `None` once its history is in, or the live events waiting for
/// the import that is still running.
pub type Introduced = Arc<Mutex<HashMap<String, Option<Vec<Event>>>>>;

impl Net {
    /// First contact with a room: learn its creator and recent speakers.
    /// Runs in the background, at most [`INTRO_TASKS`] at a time; when all
    /// are busy the room is tried again on its next message.
    /// `event` (a live message of `room`) is held and handled after the
    /// import; it is given back when it can be handled right away.
    pub(crate) fn introduce(
        &self,
        bot: &SharedBot,
        room: &str,
        event: Option<Event>,
    ) -> Option<Event> {
        let Ok(id) = EventId::from_hex(room) else {
            return event;
        };
        let mut map = self.introduced.lock().expect("introduced lock");
        match map.get_mut(room) {
            Some(None) => return event,
            Some(Some(held)) if held.len() < INTRO_HOLD => {
                held.extend(event);
                return None;
            }
            Some(Some(_)) => return event,
            None => {}
        }
        if map.len() >= INTRO_MAX_ROOMS {
            return event;
        }
        let Ok(permit) = self.intro_tasks.clone().try_acquire_owned() else {
            return event;
        };
        map.insert(room.to_owned(), Some(event.into_iter().collect()));
        drop(map);
        let (net, bot, room) = (self.clone(), bot.clone(), room.to_owned());
        tokio::spawn(async move {
            let _permit = permit;
            let history = net.fetch_history(&room, id).await;
            if let Err(e) = &history {
                tracing::warn!(room = %room, "room history failed: {e:#}");
            }
            let held = {
                let mut map = net.introduced.lock().expect("introduced lock");
                let held = map.remove(&room).flatten().unwrap_or_default();
                if history.is_ok() {
                    map.insert(room.clone(), None);
                }
                held
            };
            let list = history.unwrap_or_default();
            let out = call(&bot, move |b| {
                b.ingest_history(&room, &list)?;
                for e in &held {
                    b.handle_event(e)?;
                }
                Ok(())
            })
            .await;
            if let Ok(out) = out {
                let _ = net.out_tx.send(out);
            }
        });
        None
    }

    async fn fetch_history(&self, room: &str, id: EventId) -> Result<Vec<Event>> {
        let since = Timestamp::from_secs(wall_now().saturating_sub(HISTORY_SECS));
        let filters = vec![
            Filter::new().kind(Kind::ChannelCreation).id(id),
            Filter::new()
                .kind(Kind::ChannelMessage)
                .event(id)
                .since(since)
                .limit(HISTORY_LIMIT),
        ];
        let events = self
            .client
            .fetch_events(filters)
            .timeout(FETCH_TIMEOUT)
            .await?;
        tracing::debug!(room, n = events.len(), "room history");
        Ok(events.into_iter().take(HISTORY_LIMIT + 1).collect())
    }
}
