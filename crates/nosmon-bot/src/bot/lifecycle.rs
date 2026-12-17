//! Start and stop: downtime is skipped by every timer, and a normal stop
//! writes every monster's state plus the stop time to the log.

use anyhow::Result;

use super::Bot;
use crate::clock::wall_now;
use crate::entry::Entry;
use crate::snapshot::MonsterSnap;

impl Bot {
    /// Called once at start. The downtime runs from the last normal stop
    /// (or, after a crash, the newest log entry) to now; it is recorded so a
    /// replay of the log shifts the same timers.
    pub(crate) fn resume_after_downtime(&mut self) -> Result<()> {
        let now = self.now();
        let last = self.world.stopped_at.or(self.db.last_log_at()?);
        let Some(stopped_at) = last else {
            return Ok(());
        };
        if self.world.monsters.is_empty() && self.world.seedings.is_empty() {
            return Ok(());
        }
        self.record(Entry::Resumed {
            at: now.max(stopped_at),
            stopped_at,
        })
    }

    /// Normal stop (SIGTERM / Ctrl-C): replies still waiting for a picture
    /// go out without it, then the state of every monster and the stop time.
    pub fn shutdown(&mut self) -> Result<()> {
        self.publish_picture_replies(true)?;
        let now = self.now();
        let ids: Vec<String> = self.world.monsters.keys().cloned().collect();
        for id in ids {
            let snap = MonsterSnap::from_monster(&self.world.monsters[&id].monster);
            self.record(Entry::State {
                cause: "shutdown".into(),
                snap,
            })?;
        }
        self.record(Entry::Shutdown { at: now })
    }

    /// Drops per-person limiter entries that no longer matter.
    pub(crate) fn purge_limiters(&mut self) {
        let wall = wall_now();
        self.limiter.purge(wall);
        self.help_once.purge(wall);
        self.topic_limiter.purge(self.now());
    }
}
