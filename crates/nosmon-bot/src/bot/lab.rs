//! "おむかえ" for a monster at the lab. Accepted from any room by mention
//! and decided by the room the speaker is in:
//! - that room already has another monster (or a seeding): refused;
//! - the monster's old home: one recent speaker brings it home;
//! - another free room: three recent speakers make it the new home.

use anyhow::Result;
use nosmon_art::Action;
use nosmon_core::runaway::{self, ADOPTIONS_NEEDED};
use nostr_sdk::prelude::Event;

use super::action_picture::with_picture;
use super::Bot;
use crate::texts;

impl Bot {
    pub(crate) fn lab_pickup(&mut self, id: &str, room: &str, event: &Event) -> Result<()> {
        let now = self.now();
        let author = event.pubkey.to_hex();
        let keys = self.voice_keys(id);
        let mut m = self.world.monsters[id].monster.clone();
        if room == self.config.lab_room {
            let text = texts::lab_pickup_from_room();
            return self.reply_pictured(&keys, id, room, event, &text, Action::Outing);
        }
        let occupied = self
            .world
            .resident_of(room)
            .is_some_and(|r| r.monster.id != id)
            || self.world.seedings.contains_key(room);
        if occupied {
            let text = texts::room_taken(&m.name);
            return self.reply_pictured(&keys, id, room, event, &text, Action::Outing);
        }
        if !self.spoke_recently(room, &author, now, event) {
            let text = texts::lab_pickup_refused();
            return self.reply_pictured(&keys, id, room, event, &text, Action::Outing);
        }
        if room == m.home {
            let events = runaway::pickup(&mut m, &author, true, now);
            let lab = self.config.lab_room.clone();
            let extra = self
                .action_picture(id, Action::Outing)
                .map(|p| (room.to_owned(), p));
            return self.commit_moves_pictured(id, m, &events, &lab, extra);
        }
        if runaway::adopt_vote(&mut m, room, &author, now) {
            let lab = self.config.lab_room.clone();
            self.world.monsters.get_mut(id).expect("exists").monster = m.clone();
            let text = texts::adopted(&m.name);
            let (here, tags) = with_picture(&text, self.action_picture(id, Action::Outing));
            self.post_tagged(&keys, room, &here, tags)?;
            self.post(&keys, &lab, &text)?;
            return self.save_and_publish(id, "adopted");
        }
        let have = m.runaway.adoptions.get(room).map_or(0, |v| v.len());
        self.world.monsters.get_mut(id).expect("exists").monster = m.clone();
        self.save_and_publish(id, "adopt-vote")?;
        let text = texts::adopt_counted(&m.name, have, ADOPTIONS_NEEDED);
        self.reply_pictured(&keys, id, room, event, &text, Action::Outing)
    }
}
