//! Commands addressed to a monster: care, status, pickup, sendhome.
//! Every reply but "not in this room" carries a picture.

use anyhow::Result;
use nosmon_art::Action;
use nosmon_core::care::{care, CareRequest};
use nosmon_core::command::{parse_monster, MonsterCommand};
use nosmon_core::monster::{CareKind, Location};
use nosmon_core::runaway::{self, PICKUPS_NEEDED, SEND_HOMES_NEEDED};
use nosmon_core::text::{care_text, refusal_text, Lang};
use nosmon_core::text_events::{adult_chatter, help_text, status_text};
use nosmon_core::voice;
use nostr_sdk::prelude::Event;

use super::action_picture::{care_action, status_action, with_picture};
use super::Bot;
use crate::clock::wall_now;
use crate::entry::Entry;
use crate::snapshot::care_key;
use crate::texts;

impl Bot {
    pub(crate) fn monster_command(&mut self, id: &str, room: &str, event: &Event) -> Result<()> {
        let Some(entry) = self.world.monsters.get(id) else {
            return Ok(());
        };
        let m = entry.monster.clone();
        let keys = self.voice_keys(id);
        let author = event.pubkey.to_hex();
        let cmd = parse_monster(&event.content);
        if matches!(m.location, Location::Lab { .. }) && cmd == MonsterCommand::Pickup {
            // From any room: decided by the room the speaker is in.
            return self.lab_pickup(id, room, event);
        }
        if m.current_room() != room {
            return self.reply(&keys, room, event, &texts::not_here(&m.name));
        }
        let kind = match &cmd {
            MonsterCommand::Warm => Some(CareKind::Warm),
            MonsterCommand::Feed(_) => Some(CareKind::Feed),
            MonsterCommand::Snack => Some(CareKind::Snack),
            MonsterCommand::Toilet => Some(CareKind::Toilet),
            MonsterCommand::Bath => Some(CareKind::Bath),
            MonsterCommand::Play(_) => Some(CareKind::Play),
            _ => None,
        };
        if let Some(kind) = kind {
            let word = match &cmd {
                MonsterCommand::Feed(w) | MonsterCommand::Play(w) => w.clone(),
                _ => None,
            };
            return self.do_care(id, room, event, kind, word.as_deref());
        }
        match cmd {
            MonsterCommand::Status => {
                let text = status_text(Lang::Ja, &m);
                self.reply_pictured(&keys, id, room, event, &text, status_action(&m))
            }
            MonsterCommand::Pickup => self.pickup(id, room, event),
            MonsterCommand::SendHome => self.send_home(id, room, event),
            _ => {
                if !self.help_once.allow(&author, wall_now()) {
                    return Ok(());
                }
                let text = help_text(Lang::Ja, Some(&m));
                self.reply_pictured(&keys, id, room, event, &text, Action::Help)
            }
        }
    }

    fn do_care(
        &mut self,
        id: &str,
        room: &str,
        event: &Event,
        kind: CareKind,
        word: Option<&str>,
    ) -> Result<()> {
        let now = self.now();
        let author = event.pubkey.to_hex();
        let sent_at = self.clock.game_time_of(event.created_at.as_secs()).min(now);
        let core_room = self.core_room(room, now);
        let keys = self.voice_keys(id);
        let mut m = self.world.monsters[id].monster.clone();
        let roll = u64::from_be_bytes(event.id.to_bytes()[..8].try_into().expect("8 bytes"));
        let req = CareRequest {
            pubkey: &author,
            kind,
            food: word.filter(|_| kind == CareKind::Feed),
            play: word.filter(|_| kind == CareKind::Play),
            roll,
            sent_at,
            now,
        };
        let result = {
            let counts = self.counts_fn(room, now);
            care(&mut m, &core_room, &req, &counts)
        };
        let o = match result {
            Ok(o) => o,
            Err(r) => {
                let text = format!(
                    "{}\n{}",
                    voice::rest_line(&m, roll),
                    refusal_text(Lang::Ja, &m.name, &r)
                );
                return self.reply_pictured(&keys, id, room, event, &text, Action::Rest);
            }
        };
        let v = |s: nosmon_core::stats::StatusView| {
            [s.hunger, s.mood, s.clean, s.toilet, s.bond, s.warmth]
        };
        self.record(Entry::Care {
            monster: id.to_owned(),
            room: room.to_owned(),
            pubkey: author,
            command: care_key(kind).to_owned(),
            at: now,
            before: v(o.before),
            after: v(o.after),
            food: o.food.map(str::to_owned),
            play: o.play.map(str::to_owned),
        })?;
        self.world.monsters.get_mut(id).expect("exists").monster = m.clone();
        // the monster's own words in 「」 first, then narration, in one post
        let mut text = care_text(Lang::Ja, &m.name, &o, now);
        if adult_chatter(&m, roll) {
            text = format!("{}\n{text}", voice::chatter_line(&m, roll / 7));
        }
        if let Some(line) = voice::care_line(&m, kind, roll) {
            text = format!("{line}\n{text}");
        }
        let picture = care_action(&o).and_then(|a| self.action_picture(id, a));
        let (text, tags) = with_picture(&text, picture);
        self.reply_tagged(&keys, room, event, &text, tags)?;
        self.save_and_publish(id, "care")
    }

    fn pickup(&mut self, id: &str, room: &str, event: &Event) -> Result<()> {
        let now = self.now();
        let author = event.pubkey.to_hex();
        let keys = self.voice_keys(id);
        let mut m = self.world.monsters[id].monster.clone();
        let home_speaker = self.spoke_recently(&m.home, &author, now, event);
        if !home_speaker {
            let text = texts::pickup_refused();
            return self.reply_pictured(&keys, id, room, event, &text, Action::Outing);
        }
        let events = runaway::pickup(&mut m, &author, true, now);
        if events.is_empty() {
            let have = m.runaway.pickups.len();
            self.world.monsters.get_mut(id).expect("exists").monster = m.clone();
            self.save_and_publish(id, "pickup")?;
            let text = texts::pickup_counted(&m.name, have, PICKUPS_NEEDED);
            return self.reply_pictured(&keys, id, room, event, &text, Action::Outing);
        }
        let visited = room.to_owned();
        let outing = self.action_picture(id, Action::Outing);
        let extra = outing.map(|p| (visited.clone(), p));
        self.commit_moves_pictured(id, m, &events, &visited, extra)
    }

    fn send_home(&mut self, id: &str, room: &str, event: &Event) -> Result<()> {
        let now = self.now();
        let author = event.pubkey.to_hex();
        let keys = self.voice_keys(id);
        let mut m = self.world.monsters[id].monster.clone();
        let resident = self.spoke_recently(room, &author, now, event);
        if !resident || !matches!(m.location, Location::Visiting { .. }) {
            let text = texts::send_home_refused();
            return self.reply_pictured(&keys, id, room, event, &text, Action::Outing);
        }
        let events = runaway::send_home(&mut m, &author, true);
        if events.is_empty() {
            let have = m.runaway.send_homes.len();
            self.world.monsters.get_mut(id).expect("exists").monster = m.clone();
            self.save_and_publish(id, "sendhome")?;
            let text = texts::send_home_counted(&m.name, have, SEND_HOMES_NEEDED);
            return self.reply_pictured(&keys, id, room, event, &text, Action::Outing);
        }
        let visited = room.to_owned();
        let outing = self.action_picture(id, Action::Outing);
        let extra = outing.map(|p| (visited.clone(), p));
        self.commit_moves_pictured(id, m, &events, &visited, extra)
    }
}
