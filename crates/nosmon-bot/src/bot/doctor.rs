//! Doctor commands: seed, name, help, dex, stop; and the name draw.

use anyhow::Result;
use nosmon_art::Genome;
use nosmon_core::clock::DAY;
use nosmon_core::command::{parse_doctor, DoctorCommand};
use nosmon_core::monster::Monster;
use nosmon_core::naming::{draw_index, validate_name, DeadlineOutcome};
use nosmon_core::text::Lang;
use nosmon_core::text_events::help_text;
use nostr_sdk::prelude::Event;
use sha2::{Digest, Sha256};

use super::Bot;
use crate::clock::wall_now;
use crate::entry::Entry;
use crate::snapshot::MonsterSnap;
use crate::texts::{self, SeedRefusal};

const SEED_MIN_MESSAGES: u32 = 3;

impl Bot {
    pub(crate) fn doctor_command(&mut self, room: &str, event: &Event) -> Result<()> {
        let author = event.pubkey.to_hex();
        let now = self.now();
        match parse_doctor(&event.content) {
            DoctorCommand::Seed => {
                let text = match self.seed_refusal(room, &author, now) {
                    Some(r) => texts::seed_refused(&r),
                    None => {
                        self.record(Entry::Seeded {
                            room: room.to_owned(),
                            by: author,
                            at: now,
                            deadline: now + nosmon_core::naming::NAMING_WINDOW,
                        })?;
                        texts::seeded(&self.config.doctor_name)
                    }
                };
                self.doctor_reply(room, event, &text)
            }
            DoctorCommand::Name(raw) => {
                let text = self.submit_name(room, &author, &raw, now)?;
                self.doctor_reply(room, event, &text)
            }
            DoctorCommand::Help => {
                let m = self.world.in_room(room).first().map(|e| e.monster.clone());
                self.doctor_reply(room, event, &help_text(Lang::Ja, m.as_ref()))
            }
            DoctorCommand::Dex => {
                let list: Vec<String> = self.world.dex.iter().cloned().collect();
                self.doctor_reply(room, event, &texts::dex(&list))
            }
            DoctorCommand::Stop => {
                let creator = self.db.room_creator(room)?;
                if creator.as_deref() == Some(author.as_str()) {
                    self.doctor_reply(room, event, &texts::stopped())?;
                    self.record(Entry::Stopped {
                        room: room.to_owned(),
                        by: author,
                    })
                } else {
                    self.doctor_reply(room, event, &texts::stop_refused())
                }
            }
            DoctorCommand::Unknown(_) => {
                if !self.help_once.allow(&author, wall_now()) {
                    return Ok(());
                }
                self.doctor_reply(room, event, &help_text(Lang::Ja, None))
            }
        }
    }

    fn seed_refusal(&self, room: &str, author: &str, now: u64) -> Option<SeedRefusal> {
        if self.world.resident_of(room).is_some() {
            return Some(SeedRefusal::HasMonster);
        }
        if self.world.seedings.contains_key(room) {
            return Some(SeedRefusal::AlreadySeeding);
        }
        if !self.account_old_enough(author, now) {
            return Some(SeedRefusal::NewAccount);
        }
        let have = self
            .db
            .speech_count(room, author, now.saturating_sub(7 * DAY))
            .unwrap_or(0);
        // The seeding message itself is already recorded; do not count it.
        let have = have.saturating_sub(1);
        (have < SEED_MIN_MESSAGES).then_some(SeedRefusal::NotEnoughSpeech { have })
    }

    fn submit_name(&mut self, room: &str, author: &str, raw: &str, now: u64) -> Result<String> {
        let Some(seeding) = self.world.seedings.get(room) else {
            return Ok(texts::not_seeding());
        };
        if seeding.draw.is_some() || !seeding.book.is_open(now) {
            return Ok(texts::not_seeding());
        }
        let name = match validate_name(raw) {
            Ok(n) => n,
            Err(r) => return Ok(texts::name_rejected(r)),
        };
        self.record(Entry::NameSubmitted {
            room: room.to_owned(),
            pubkey: author.to_owned(),
            name,
            at: now,
        })?;
        let book = &self.world.seedings[room].book;
        Ok(texts::candidates(
            &book.ordered(),
            book.deadline.saturating_sub(now),
        ))
    }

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
                self.doctor_post(room, &texts::draw_published(&list, &hash))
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

    /// The first non-bot kind 42 after the list was published is R.
    pub(crate) fn finish_draw(&mut self, room: &str, r_event: &Event) -> Result<()> {
        let Some(seeding) = self.world.seedings.get(room) else {
            return Ok(());
        };
        let Some((_, hash)) = seeding.draw.clone() else {
            return Ok(());
        };
        let ordered = seeding.book.ordered();
        if ordered.is_empty() {
            return Ok(());
        }
        let r = r_event.id.to_bytes();
        let index = draw_index(&hash, &r, ordered.len());
        let name = ordered[index].name.clone();
        let count = ordered.len();
        let now = self.now();

        let digest = Sha256::new()
            .chain_update(room.as_bytes())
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
        self.record(Entry::Born {
            room: room.to_owned(),
            r: r_event.id.to_hex(),
            index,
            snap: MonsterSnap::from_monster(&monster),
        })?;
        self.register_monster(&id);
        self.doctor_post(
            room,
            &texts::born(&name, &r_event.id.to_hex(), index, count),
        )?;
        self.publish_profile(&id)?;
        self.publish_state(&id)
    }
}
