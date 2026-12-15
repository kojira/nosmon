//! Account age, speech records and the "lively room" counting rules.
//!
//! Account age counts from the first time the bot received something from
//! the pubkey (game time from the injected clock), never from `created_at`.
//! The only exception is the first history import of a bootstrap room
//! during the bootstrap period (see [`Bot::ingest_history`]).

use nosmon_core::clock::{Timestamp, DAY};
use nosmon_core::room::{Room, LIVELY_WINDOW};
use nostr_sdk::prelude::{Event, Kind, PublicKey};

use super::{Bot, ACCOUNT_MIN_AGE};
use crate::bot::channel_of;
use crate::clock::skewed;

impl Bot {
    /// Account known to the bot for at least 7 days.
    pub(crate) fn account_old_enough(&self, pk: &str, now: Timestamp) -> bool {
        self.db
            .first_seen(pk)
            .ok()
            .flatten()
            .is_some_and(|t| t + ACCOUNT_MIN_AGE <= now)
    }

    /// Notes that something from `pk` was received just now.
    pub(crate) fn note_received(&self, pk: &PublicKey) {
        let _ = self.db.note_account(&pk.to_hex(), self.now());
    }

    /// Game time of an event, or `None` when its `created_at` is more than
    /// 10 minutes away from the receipt time.
    pub(crate) fn speech_time(&self, event: &Event) -> Option<Timestamp> {
        (!skewed(event.created_at.as_secs())).then(|| self.now())
    }

    /// Recent speech of `room` as a core `Room` (only who and when).
    pub(crate) fn core_room(&self, room: &str, now: Timestamp) -> Room {
        let mut r = Room::new(room);
        let since = now.saturating_sub(LIVELY_WINDOW);
        for (pk, at) in self.db.recent_speech(room, since).unwrap_or_default() {
            r.record(&pk, at);
        }
        r.last_message_at = self.db.last_speech_at(room).ok().flatten();
        r
    }

    /// Who counts toward liveliness: old accounts that spoke in the room
    /// before the current 30-minute window.
    pub(crate) fn counts_fn(&self, room: &str, now: Timestamp) -> impl Fn(&str) -> bool + '_ {
        let room = room.to_owned();
        let before = now.saturating_sub(LIVELY_WINDOW);
        move |pk: &str| {
            self.account_old_enough(pk, now)
                && self.db.speech_between(&room, pk, 0, before).unwrap_or(0) > 0
        }
    }

    /// `pk` spoke in `room` in the last 7 days before `command`. The
    /// command itself is already recorded as speech and is not counted.
    pub(crate) fn spoke_recently(
        &self,
        room: &str,
        pk: &str,
        now: Timestamp,
        command: &Event,
    ) -> bool {
        let since = now.saturating_sub(ACCOUNT_MIN_AGE);
        let have = self.db.speech_count(room, pk, since).unwrap_or(0);
        let own = channel_of(command).as_deref() == Some(room)
            && command.pubkey.to_hex() == pk
            && !skewed(command.created_at.as_secs());
        have > u32::from(own)
    }

    /// The bootstrap period: the first days after the database was created.
    fn in_bootstrap(&self, now: Timestamp) -> bool {
        now < self.created_at + self.config.bootstrap_days * DAY
    }

    /// End of a room introduction: imports `history` when the fetch
    /// succeeded (`None` = failed: nothing is imported and the room stays
    /// not ingested), then handles the live events held meanwhile.
    pub fn finish_intro(
        &mut self,
        room: &str,
        history: Option<&[Event]>,
        held: &[Event],
    ) -> anyhow::Result<()> {
        if let Some(list) = history {
            self.ingest_history(room, list)?;
        }
        for e in held {
            self.handle_event(e)?;
        }
        Ok(())
    }

    /// Past messages of `room` fetched when the room is first seen. Only
    /// who and when are kept; commands are left to the live subscription.
    ///
    /// On the first import of a room, speech is kept at its `created_at`
    /// (never later than now). Only for a bootstrap room during the
    /// bootstrap period does `created_at` also set the account age;
    /// otherwise accounts count from now. Later imports keep only messages
    /// within 10 minutes of now, at the receipt time.
    pub fn ingest_history(&mut self, room: &str, events: &[Event]) -> anyhow::Result<()> {
        let now = self.now();
        let first = !self.db.is_ingested(room)?;
        let trusted = first
            && self.in_bootstrap(now)
            && self.config.bootstrap_room_list().iter().any(|r| r == room);
        for e in events {
            if e.verify().is_err() {
                continue;
            }
            if e.kind == Kind::ChannelCreation {
                self.handle_event(e)?;
                continue;
            }
            if e.kind != Kind::ChannelMessage
                || self.is_bot(&e.pubkey)
                || self.is_command(e)
                || channel_of(e).as_deref() != Some(room)
                || !self.db.mark_seen(&e.id.to_hex(), now)?
            {
                continue;
            }
            let pk = e.pubkey.to_hex();
            let at = if first {
                self.clock.game_time_of(e.created_at.as_secs()).min(now)
            } else {
                match self.speech_time(e) {
                    Some(at) => at,
                    None => continue,
                }
            };
            self.db.note_account(&pk, if trusted { at } else { now })?;
            self.db.record_speech(room, &pk, at, "[]")?;
        }
        // Only a finished import counts; a failed one leaves `first` for the retry.
        self.db.mark_ingested(room)?;
        Ok(())
    }
}
