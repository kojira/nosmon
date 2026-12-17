//! The name draw: deadline → list and H, then R from the messages of the
//! minute after the deadline, then the egg. One name hatches at once.

use anyhow::Result;
use nosmon_art::Genome;
use nosmon_core::monster::Monster;
use nosmon_core::naming::{combine_r, draw_index, parse_event_id, DeadlineOutcome};
use nostr_sdk::prelude::{Event, ToBech32};
use sha2::{Digest, Sha256};

use super::Bot;
use crate::entry::Entry;
use crate::snapshot::MonsterSnap;
use crate::texts;

impl Bot {
    /// Called from the tick when a naming deadline has passed.
    pub(crate) fn close_naming(&mut self, room: &str) -> Result<()> {
        let Some(seeding) = self.world.seedings.get(room) else {
            return Ok(());
        };
        let mut book = seeding.book.clone();
        match book.close() {
            DeadlineOutcome::Draw { list, hash } => {
                let hash = hex::encode(hash);
                self.record(Entry::DrawPublished {
                    room: room.to_owned(),
                    list: list.clone(),
                    hash: hash.clone(),
                })?;
                // A single name needs no draw: hatch right away.
                if list.lines().count() == 1 {
                    return self.finish_draw(room);
                }
                self.doctor_post(room, &texts::draw_published(&list))
            }
            DeadlineOutcome::Extended { deadline } => {
                self.record(Entry::NamingExtended {
                    room: room.to_owned(),
                    deadline,
                })?;
                self.doctor_post(room, &texts::naming_extended())
            }
            DeadlineOutcome::Cancelled => {
                self.record(Entry::NamingCancelled {
                    room: room.to_owned(),
                })?;
                self.doctor_post(room, &texts::naming_cancelled())
            }
        }
    }

    /// Keeps the id of a message received after the
    /// deadline while the R window is still open.
    pub(crate) fn note_draw_message(&mut self, room: &str, event: &Event, at: u64) -> Result<()> {
        let Some(s) = self.world.seedings.get(room) else {
            return Ok(());
        };
        let open = s.draw_window_end().is_none_or(|end| at < end);
        // Also before the list is out: the window starts at the deadline.
        if at < s.book.deadline || !open {
            return Ok(());
        }
        self.record(Entry::DrawMessage {
            room: room.to_owned(),
            id: event.id.to_hex(),
            at,
        })
    }

    /// Rooms whose R window has closed (checked by the tick).
    pub(crate) fn draws_due(&self, now: u64) -> Vec<String> {
        self.world
            .seedings
            .iter()
            .filter(|(room, s)| {
                s.draw.is_some()
                    && !self.room_blocked(room)
                    && s.draw_window_end().is_some_and(|end| now >= end)
            })
            .map(|(room, _)| room.clone())
            .collect()
    }

    /// R = SHA256 of the sorted window ids; then the name and the egg.
    pub(crate) fn finish_draw(&mut self, room: &str) -> Result<()> {
        let Some(seeding) = self.world.seedings.get(room) else {
            return Ok(());
        };
        let Some((_, hash)) = seeding.draw.clone() else {
            return Ok(());
        };
        let ordered = seeding.book.ordered();
        let ids = seeding.draw_ids();
        let raw: Vec<[u8; 32]> = ids.iter().filter_map(|i| parse_event_id(i)).collect();
        if ordered.is_empty() || (raw.is_empty() && ordered.len() > 1) {
            return Ok(());
        }
        let r = combine_r(&raw);
        let index = draw_index(&hash, &r, ordered.len());
        let name = ordered[index].name.clone();
        let now = self.now();

        let digest = Sha256::new()
            .chain_update(room.as_bytes())
            .chain_update(hash)
            .chain_update(r)
            .finalize();
        let id = hex::encode(&digest[..8]);
        let seed = u64::from_be_bytes(digest[8..16].try_into().expect("8 bytes"));
        let neighbours: Vec<Genome> = self
            .world
            .in_room(room)
            .iter()
            .map(|e| e.monster.genome)
            .collect();
        let genome = Genome::from_seed_distinct(seed, &neighbours);
        let monster = Monster::new_egg(&id, &name, genome, room, now);
        let r_hex = hex::encode(r);
        let first_find = !self.world.dex.contains("egg");
        self.record(Entry::Born {
            room: room.to_owned(),
            r: r_hex.clone(),
            index,
            snap: MonsterSnap::from_monster(&monster),
        })?;
        self.register_monster(&id);
        let picture = self.ensure_picture(&id)?;
        let npub = self.monster_keys(&id).public_key().to_bech32()?;
        self.doctor_post(room, &texts::born(&name, &npub, &picture))?;
        self.publish_profile(&id)?;
        self.publish_state(&id)?;
        self.record_species(&id, first_find, now)
    }
}
