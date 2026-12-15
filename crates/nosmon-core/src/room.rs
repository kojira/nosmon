//! A chat room's recent speech: only who spoke and when, never the text.

use std::collections::{BTreeSet, VecDeque};

use crate::clock::{Timestamp, HOUR, MINUTE};

/// Window used for the "lively room" check.
pub const LIVELY_WINDOW: u64 = 30 * MINUTE;
/// No speech for this long puts the room to sleep.
pub const DORMANT_AFTER: u64 = 72 * HOUR;
pub const LIVELY_MIN_SPEAKERS: usize = 2;
pub const LIVELY_MIN_MESSAGES: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Utterance {
    pub pubkey: String,
    pub at: Timestamp,
}

#[derive(Debug, Clone, Default)]
pub struct Room {
    pub id: String,
    history: VecDeque<Utterance>,
    pub last_message_at: Option<Timestamp>,
    pub last_care_at: Option<Timestamp>,
}

/// Result of the lively check, also published as `room_ok`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Liveliness {
    pub speakers: usize,
    pub messages: usize,
}

impl Liveliness {
    pub fn ok(&self) -> bool {
        self.speakers >= LIVELY_MIN_SPEAKERS && self.messages >= LIVELY_MIN_MESSAGES
    }
}

impl Room {
    pub fn new(id: impl Into<String>) -> Self {
        Room {
            id: id.into(),
            ..Default::default()
        }
    }

    /// Records a non-bot message. Old entries outside the window are dropped.
    pub fn record(&mut self, pubkey: &str, at: Timestamp) {
        self.history.push_back(Utterance {
            pubkey: pubkey.to_owned(),
            at,
        });
        self.last_message_at = Some(self.last_message_at.map_or(at, |t| t.max(at)));
        self.prune(at);
    }

    pub fn prune(&mut self, now: Timestamp) {
        while self
            .history
            .front()
            .is_some_and(|u| u.at + LIVELY_WINDOW <= now)
        {
            self.history.pop_front();
        }
    }

    pub fn is_dormant(&self, now: Timestamp) -> bool {
        match self.last_message_at {
            Some(t) => now.saturating_sub(t) >= DORMANT_AFTER,
            None => true,
        }
    }

    /// Speakers and messages within the window from people that `counts`
    /// accepts (account age and past speech are decided by the caller).
    pub fn liveliness(&self, now: Timestamp, counts: &dyn Fn(&str) -> bool) -> Liveliness {
        let recent = self
            .history
            .iter()
            .filter(|u| u.at <= now && u.at + LIVELY_WINDOW > now && counts(&u.pubkey));
        let mut speakers = BTreeSet::new();
        let mut messages = 0;
        for u in recent {
            speakers.insert(u.pubkey.as_str());
            messages += 1;
        }
        Liveliness {
            speakers: speakers.len(),
            messages,
        }
    }
}
