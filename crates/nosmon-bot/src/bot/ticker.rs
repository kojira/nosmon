//! The 1-minute tick: naming deadlines and draws, decay, stages, runaway,
//! hourly state.

use anyhow::Result;
use nosmon_art::Stage;
use nosmon_core::clock::DAY;
use nosmon_core::monster::{CareKind, Monster};
use nosmon_core::runaway::{choose_destination, run_away, Destination};
use nosmon_core::text::{species_key, Lang};
use nosmon_core::text_events::{event_text, runaway_text, side_by_side_text};
use nosmon_core::tick::{tick, TickContext, TickEvent};
use nostr_sdk::prelude::{EventId, Nip19Event, RelayUrl, Tag, ToBech32};

use super::action_picture::{with_picture, ActionPicture};
use super::Bot;
use crate::art::look_key;

impl Bot {
    /// Advances the game to "now". Call about once a minute.
    pub fn tick(&mut self) -> Result<()> {
        let now = self.now();
        self.drain_topics()?;
        self.purge_limiters();
        for room in self.draws_due(now) {
            self.finish_draw(&room)?;
        }
        let due: Vec<String> = self
            .world
            .seedings
            .iter()
            .filter(|(room, s)| {
                s.draw.is_none() && !s.book.is_open(now) && !self.room_blocked(room)
            })
            .map(|(room, _)| room.clone())
            .collect();
        for room in due {
            self.close_naming(&room)?;
        }
        let ids: Vec<String> = self.world.monsters.keys().cloned().collect();
        for id in ids {
            self.tick_monster(&id, now)?;
        }
        self.pump_portraits()
    }

    fn tick_monster(&mut self, id: &str, now: u64) -> Result<()> {
        let mut m = self.world.monsters[id].monster.clone();
        if self.room_blocked(m.current_room()) {
            m.resume(now);
            self.world.monsters.get_mut(id).expect("exists").monster = m;
            return Ok(());
        }
        let dormant = self.core_room(m.current_room(), now).is_dormant(now);
        let lab = self.config.lab_room.clone();
        let events = tick(
            &mut m,
            &TickContext {
                now,
                dormant,
                lab_room: &lab,
            },
        );
        if events.is_empty() {
            self.world.monsters.get_mut(id).expect("exists").monster = m;
            if self.state_is_stale(id, now) {
                // hourly, and once after each start: the profile text may have changed
                if !self.last_state_at.contains_key(id) {
                    self.publish_profile(id)?;
                }
                self.save_and_publish(id, "hourly")?;
            }
            return Ok(());
        }
        self.commit_moves(id, m, &events, "tick")
    }

    /// Stores the changed monster, announces `events` and republishes.
    pub(crate) fn commit_moves(
        &mut self,
        id: &str,
        m: Monster,
        events: &[TickEvent],
        cause: &str,
    ) -> Result<()> {
        self.commit_moves_pictured(id, m, events, cause, None)
    }

    /// Like [`Bot::commit_moves`]; `extra` is a picture for the first post
    /// in its room (the outing after a pickup or a send home) when that post
    /// does not already show the new look.
    pub(crate) fn commit_moves_pictured(
        &mut self,
        id: &str,
        mut m: Monster,
        events: &[TickEvent],
        cause: &str,
        extra: Option<(String, ActionPicture)>,
    ) -> Result<()> {
        let old = self.world.monsters[id].monster.clone();
        let old_look = look_key(&old);
        let now = self.now();
        // a new stage's news waits for its portrait and is shown with it
        let stage_name = super::portraits::portrait_stage(m.stage).filter(|_| m.stage != old.stage);
        let debut_waits = stage_name.is_some_and(|s| self.debut_can_wait(id, s));
        let mut news: Vec<String> = Vec::new();
        let mut posts: Vec<(String, String)> = Vec::new();
        for ev in events {
            if *ev == TickEvent::RunawayDue {
                let dest = self.runaway_destination(&m, now);
                run_away(&mut m, &dest, now);
                let (home_text, dest_text) = runaway_text(Lang::Ja, &m.name, &self.nevent(&dest));
                posts.push((m.home.clone(), home_text));
                posts.push((dest.clone(), dest_text));
                if let Some(r) = self.world.resident_of(&dest) {
                    let line = side_by_side_text(Lang::Ja, &m.name, &r.monster.name);
                    posts.push((dest, line));
                }
                continue;
            }
            let Some(mut text) = event_text(Lang::Ja, &m.name, ev) else {
                continue;
            };
            let stage_news = matches!(
                ev,
                TickEvent::Hatched { .. }
                    | TickEvent::BecameAdult { .. }
                    | TickEvent::BecameElder { .. }
            );
            if debut_waits && stage_news {
                news.push(text);
                continue;
            }
            if matches!(ev, TickEvent::Hatched { .. }) {
                // its first cry
                if let Some(cry) = nosmon_core::voice::care_line(&m, CareKind::Feed, now) {
                    text = format!("{cry}\n{text}");
                }
            }
            let mut rooms = vec![m.current_room().to_owned()];
            if matches!(ev, TickEvent::ReturnedHome { .. } | TickEvent::TakenToLab) {
                rooms.push(old.current_room().to_owned());
                rooms.push(m.home.clone());
            }
            rooms.sort();
            rooms.dedup();
            posts.extend(rooms.into_iter().map(|r| (r, text.clone())));
        }
        self.world.monsters.get_mut(id).expect("exists").monster = m.clone();
        // a new look shows its picture: an egg's drawing; a hatched one is
        // shown only by its portrait (with the stage news, see above)
        let mut shown = std::collections::BTreeSet::new();
        if look_key(&m) != old_look && m.stage == Stage::Egg {
            let picture = self.ensure_picture(id)?;
            if !picture.is_empty() {
                // once per room, on the first line posted there
                for p in posts.iter_mut() {
                    if shown.insert(p.0.clone()) {
                        p.1 = format!("{}\n{picture}", p.1);
                    }
                }
            }
        }
        let mut tags: Vec<Vec<Tag>> = vec![Vec::new(); posts.len()];
        if let Some((room, picture)) = extra.filter(|(r, _)| !shown.contains(r)) {
            if let Some(i) = posts.iter().position(|p| p.0 == room) {
                let (text, t) = with_picture(&posts[i].1, Some(picture));
                posts[i].1 = text;
                tags[i] = t;
            }
        }
        let keys = self.voice_keys(id);
        for ((room, text), tags) in posts.into_iter().zip(tags) {
            if !self.room_blocked(&room) {
                self.post_tagged(&keys, &room, &text, tags)?;
            }
        }
        let species = species_key(&m);
        // checked before the state entry, which may infer the find
        let first_find = !self.world.dex.contains(&species);
        self.save_and_publish(id, cause)?;
        if species != species_key(&old) {
            self.record_species(id, first_find, now)?;
        }
        if look_key(&m) != old_look {
            self.publish_profile(id)?;
        }
        if let (Some(stage), true) = (stage_name, debut_waits) {
            self.wait_debut(id, stage, &news.join("\n"))?;
        }
        Ok(())
    }

    fn runaway_destination(&self, m: &Monster, now: u64) -> String {
        let candidates: Vec<Destination> = self
            .world
            .monsters
            .values()
            .filter(|e| e.monster.id != m.id)
            .map(|e| {
                let room = e.monster.home.clone();
                Destination {
                    dormant: self.core_room(&room, now).is_dormant(now),
                    flagged: self.room_blocked(&room),
                    waiting: e.monster.is_away(),
                    has_monster: true,
                    cares_last_24h: self.world.cares_since(&room, now.saturating_sub(DAY)),
                    room,
                }
            })
            .collect();
        choose_destination(&m.home, &candidates, &self.config.lab_room)
    }

    /// nevent of a channel with its relay hints and the configured relays.
    fn nevent(&self, room: &str) -> String {
        let Ok(id) = EventId::from_hex(room) else {
            return room.to_owned();
        };
        let mut hints = self.db.room_relays(room).unwrap_or_default();
        hints.extend(self.config.relays.iter().cloned());
        hints.dedup();
        let relays = hints.into_iter().filter_map(|r| RelayUrl::parse(&r).ok());
        Nip19Event::new(id)
            .relays(relays)
            .to_bech32()
            .unwrap_or_else(|_| room.to_owned())
    }

    /// Daily SQLite backup next to the database.
    pub fn backup(&self, day: u64) -> Result<()> {
        let path = self.config.data_dir.join(format!("backup-{day}.sqlite3"));
        self.db.backup_to(&path)
    }
}
