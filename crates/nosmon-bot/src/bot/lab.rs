//! "おむかえ" for a monster at the lab. Accepted from any room by mention
//! and decided by the room the speaker is in:
//! - that room already has another monster (or a seeding): refused;
//! - the monster's old home: one recent speaker brings it home;
//! - another free room: three recent speakers make it the new home.

use anyhow::Result;
use nosmon_core::runaway::{self, ADOPTIONS_NEEDED};
use nostr_sdk::prelude::Event;

use super::Bot;
use crate::texts;

impl Bot {
    pub(crate) fn lab_pickup(&mut self, id: &str, room: &str, event: &Event) -> Result<()> {
        let now = self.now();
        let author = event.pubkey.to_hex();
        // the doctor tells the room what the monster did
        let keys = self.doctor.clone();
        let mut m = self.world.monsters[id].monster.clone();
        if room == self.config.lab_room {
            return self.reply(&keys, room, event, &texts::lab_pickup_from_room());
        }
        let occupied = self
            .world
            .resident_of(room)
            .is_some_and(|r| r.monster.id != id)
            || self.world.seedings.contains_key(room);
        if occupied {
            return self.reply(&keys, room, event, &texts::room_taken(&m.name));
        }
        if !self.spoke_recently(room, &author, now, event) {
            return self.reply(&keys, room, event, &texts::lab_pickup_refused());
        }
        if room == m.home {
            let events = runaway::pickup(&mut m, &author, true, now);
            let lab = self.config.lab_room.clone();
            return self.commit_moves(id, m, &events, &lab);
        }
        if runaway::adopt_vote(&mut m, room, &author, now) {
            let lab = self.config.lab_room.clone();
            self.world.monsters.get_mut(id).expect("exists").monster = m.clone();
            let text = texts::adopted(&m.name);
            self.post(&keys, room, &text)?;
            self.post(&keys, &lab, &text)?;
            return self.save_and_publish(id, "adopted");
        }
        let have = m.runaway.adoptions.get(room).map_or(0, |v| v.len());
        self.world.monsters.get_mut(id).expect("exists").monster = m.clone();
        self.save_and_publish(id, "adopt-vote")?;
        let text = texts::adopt_counted(&m.name, have, ADOPTIONS_NEEDED);
        self.reply(&keys, room, event, &text)
    }
}
