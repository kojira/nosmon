//! Doctor commands: seed, name, help, dex, stop.

use anyhow::Result;
use nosmon_core::clock::DAY;
use nosmon_core::command::{parse_doctor, DoctorCommand};
use nosmon_core::naming::validate_name;
use nosmon_core::text::Lang;
use nosmon_core::text_events::help_text;
use nostr_sdk::prelude::Event;

use super::Bot;
use crate::clock::wall_now;
use crate::entry::Entry;
use crate::texts::{self, SeedRefusal};

const SEED_MIN_MESSAGES: u32 = 3;

impl Bot {
    pub(crate) fn doctor_command(&mut self, room: &str, event: &Event) -> Result<()> {
        let author = event.pubkey.to_hex();
        let now = self.now();
        match parse_doctor(&event.content) {
            DoctorCommand::Seed if self.config.seed_zap_sats > 0 => self.ask_seed_zap(room, event),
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
            DoctorCommand::Dex(_) => {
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
            DoctorCommand::Close => {
                let open = self
                    .world
                    .seedings
                    .get(room)
                    .is_some_and(|s| s.draw.is_none() && s.book.is_open(now));
                if !open {
                    return self.doctor_reply(room, event, &texts::not_seeding());
                }
                if self.world.seedings[room].book.candidates.is_empty() {
                    return self.doctor_reply(room, event, &texts::close_without_names());
                }
                self.record(Entry::NamingClosed {
                    room: room.to_owned(),
                    at: now,
                })?;
                self.close_naming(room)
            }
            DoctorCommand::Unknown(_) => {
                if !self.help_once.allow(&author, wall_now()) {
                    return Ok(());
                }
                self.doctor_reply(room, event, &help_text(Lang::Ja, None))
            }
        }
    }

    /// Why `room` cannot get a new seeding right now, apart from speech.
    pub(crate) fn room_refusal(&self, room: &str) -> Option<SeedRefusal> {
        if self.world.resident_of(room).is_some() {
            return Some(SeedRefusal::HasMonster);
        }
        if self.world.seedings.contains_key(room) {
            return Some(SeedRefusal::AlreadySeeding);
        }
        None
    }

    fn seed_refusal(&self, room: &str, author: &str, now: u64) -> Option<SeedRefusal> {
        if let Some(r) = self.room_refusal(room) {
            return Some(r);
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
}
