//! In-memory game state, rebuilt from the append-only log.

use std::collections::{BTreeMap, BTreeSet};

use nosmon_core::monster::Monster;
use nosmon_core::naming::NamingBook;

use crate::dex_book::DexBook;
use crate::entry::Entry;
use crate::portrait_book::PortraitBook;

/// R is built from messages received in this window after the deadline.
pub const DRAW_WINDOW: u64 = 60;

/// Seeding state of a room before the monster exists.
#[derive(Debug, Clone)]
pub struct Seeding {
    pub by: String,
    pub book: NamingBook,
    /// Set after the list and H are published; waiting for R.
    pub draw: Option<(String, [u8; 32])>,
    /// (event id, receipt time) of messages in the R window.
    pub draw_messages: Vec<(String, u64)>,
}

impl Seeding {
    /// End of the R window: 10 minutes after the deadline, or, when nothing
    /// was said then, 10 minutes after the first later message.
    pub fn draw_window_end(&self) -> Option<u64> {
        let deadline = self.book.deadline;
        let first = self
            .draw_messages
            .iter()
            .map(|(_, t)| *t)
            .filter(|t| *t >= deadline)
            .min()?;
        let start = if first < deadline + DRAW_WINDOW {
            deadline
        } else {
            first
        };
        Some(start + DRAW_WINDOW)
    }

    /// Ids in the R window, sorted (hex ascending).
    pub fn draw_ids(&self) -> Vec<String> {
        let end = self.draw_window_end().unwrap_or(0);
        let mut ids: Vec<String> = self
            .draw_messages
            .iter()
            .filter(|(_, t)| *t >= self.book.deadline && *t < end)
            .map(|(i, _)| i.clone())
            .collect();
        ids.sort();
        ids
    }
}

/// A zap the doctor asked for before seeding a room.
#[derive(Debug, Clone)]
pub struct SeedAsk {
    pub room: String,
    pub at: u64,
    /// A zap to this ask already started seeding.
    pub paid: bool,
}

#[derive(Debug, Clone)]
pub struct MonsterEntry {
    pub monster: Monster,
    /// Last uploaded picture: (sha256 hex, url).
    pub picture: Option<(String, String)>,
}

#[derive(Debug, Default)]
pub struct World {
    pub seedings: BTreeMap<String, Seeding>,
    /// Doctor reply id → zap ask.
    pub seed_asks: BTreeMap<String, SeedAsk>,
    pub monsters: BTreeMap<String, MonsterEntry>,
    pub stopped: BTreeSet<String>,
    pub dex: DexBook,
    /// Care times per room (for choosing a runaway destination).
    pub care_times: BTreeMap<String, Vec<u64>>,
    /// Game time of the last normal shutdown.
    pub stopped_at: Option<u64>,
    /// Eating, play and bath pictures: look key + action → (sha256 hex, url).
    pub action_pictures: BTreeMap<String, (String, String)>,
    /// Dex pages and species pictures: key → (sha256 hex, url).
    pub dex_pictures: BTreeMap<String, (String, String)>,
    /// Generated portraits and the ones given up.
    pub portraits: PortraitBook,
}

impl World {
    pub fn replay(entries: &[Entry]) -> Self {
        let mut w = World::default();
        for e in entries {
            w.apply(e);
        }
        w
    }

    /// Applies one log entry. Live code appends an entry and then calls this,
    /// so live state and replayed state never diverge.
    pub fn apply(&mut self, e: &Entry) {
        match e {
            Entry::Seeded {
                room,
                by,
                at,
                deadline,
            } => {
                let mut book = NamingBook::open(*at);
                book.deadline = *deadline;
                self.seedings.insert(
                    room.clone(),
                    Seeding {
                        by: by.clone(),
                        book,
                        draw: None,
                        draw_messages: Vec::new(),
                    },
                );
            }
            Entry::SeedAsked { room, ask, at, .. } => {
                self.seed_asks.insert(
                    ask.clone(),
                    SeedAsk {
                        room: room.clone(),
                        at: *at,
                        paid: false,
                    },
                );
            }
            Entry::SeedZapped { ask, .. } => {
                if let Some(a) = self.seed_asks.get_mut(ask) {
                    a.paid = true;
                }
            }
            Entry::NameSubmitted {
                room,
                pubkey,
                name,
                at,
            } => {
                if let Some(s) = self.seedings.get_mut(room) {
                    let _ = s.book.submit(pubkey, name, *at);
                }
            }
            Entry::NamingExtended { room, deadline } => {
                if let Some(s) = self.seedings.get_mut(room) {
                    s.book.extended = true;
                    s.book.deadline = *deadline;
                }
            }
            Entry::NamingClosed { room, at } => {
                if let Some(s) = self.seedings.get_mut(room) {
                    s.book.deadline = s.book.deadline.min(*at);
                }
            }
            Entry::NamingCancelled { room } => {
                self.seedings.remove(room);
            }
            Entry::DrawPublished { room, list, hash } => {
                if let Some(s) = self.seedings.get_mut(room) {
                    let mut h = [0u8; 32];
                    if hex::decode_to_slice(hash, &mut h).is_ok() {
                        s.draw = Some((list.clone(), h));
                    }
                }
            }
            Entry::Born { room, snap, .. } => {
                self.seedings.remove(room);
                if let Some(m) = snap.to_monster() {
                    self.dex.infer(None, &m);
                    self.monsters.insert(
                        m.id.clone(),
                        MonsterEntry {
                            monster: m,
                            picture: None,
                        },
                    );
                }
            }
            Entry::State { snap, .. } => {
                if let (Some(m), Some(entry)) = (snap.to_monster(), self.monsters.get_mut(&snap.id))
                {
                    self.dex.infer(Some(&entry.monster), &m);
                    entry.monster = m;
                }
            }
            Entry::Picture {
                monster,
                sha256,
                url,
            } => {
                if let Some(entry) = self.monsters.get_mut(monster) {
                    entry.picture = Some((sha256.clone(), url.clone()));
                }
            }
            Entry::ActionPicture {
                key, sha256, url, ..
            } => {
                self.action_pictures
                    .insert(key.clone(), (sha256.clone(), url.clone()));
            }
            Entry::Portrait { .. }
            | Entry::PortraitGaveUp { .. }
            | Entry::DebutWaiting { .. }
            | Entry::DebutShown { .. } => self.apply_portrait(e),
            Entry::Stopped { room, .. } => {
                self.stopped.insert(room.clone());
            }
            Entry::Dex { .. } | Entry::SpeciesReached { .. } | Entry::DexPicture { .. } => {
                self.apply_dex(e)
            }
            Entry::DrawMessage { room, id, at } => {
                if let Some(s) = self.seedings.get_mut(room) {
                    if !s.draw_messages.iter().any(|(i, _)| i == id) {
                        s.draw_messages.push((id.clone(), *at));
                    }
                }
            }
            Entry::Shutdown { at } => self.stopped_at = Some(*at),
            Entry::Resumed { at, stopped_at } => self.resume(*at, *stopped_at),
            Entry::Care { room, at, .. } => {
                self.care_times.entry(room.clone()).or_default().push(*at);
            }
            Entry::Topic {
                monster,
                element,
                points,
            } => {
                let e = nosmon_core::types::element_from_key(element);
                if let (Some(e), Some(entry)) = (e, self.monsters.get_mut(monster)) {
                    entry.monster.types.add(e, *points);
                }
            }
        }
    }

    /// Skips bot downtime: monster timers and naming deadlines move later.
    fn resume(&mut self, at: u64, stopped_at: u64) {
        let offset = at.saturating_sub(stopped_at);
        for s in self.seedings.values_mut() {
            s.book.opened_at += offset;
            s.book.deadline += offset;
            s.draw_messages.iter_mut().for_each(|(_, t)| *t += offset);
        }
        for e in self.monsters.values_mut() {
            // Time between the last tick and the stop is still ticked later.
            e.monster.shift_timers(offset);
            e.monster.times.last_tick_at += offset;
        }
        self.seed_asks.values_mut().for_each(|a| a.at += offset);
        self.stopped_at = None;
    }

    /// The monster whose home is `room` and that blocks new seeding there.
    pub fn resident_of(&self, room: &str) -> Option<&MonsterEntry> {
        self.monsters
            .values()
            .find(|e| e.monster.blocks_seeding_in(room))
    }

    /// Cares in `room` at or after `since`.
    pub fn cares_since(&self, room: &str, since: u64) -> u32 {
        self.care_times
            .get(room)
            .map_or(0, |v| v.iter().filter(|&&t| t >= since).count() as u32)
    }

    /// URL of an already uploaded action picture with this PNG hash.
    pub fn action_picture_by_sha(&self, sha256: &str) -> Option<&str> {
        self.action_pictures
            .values()
            .find(|(s, _)| s == sha256)
            .map(|(_, u)| u.as_str())
    }

    /// Monsters currently located in `room` (residents and visitors).
    pub fn in_room(&self, room: &str) -> Vec<&MonsterEntry> {
        self.monsters
            .values()
            .filter(|e| e.monster.current_room() == room)
            .collect()
    }

    /// Rooms that should be watched for kind 42: homes, visits, seedings.
    pub fn watched_rooms(&self) -> BTreeSet<String> {
        let mut v: BTreeSet<String> = self.seedings.keys().cloned().collect();
        for e in self.monsters.values() {
            v.insert(e.monster.home.clone());
            v.insert(e.monster.current_room().to_owned());
        }
        v
    }
}
