//! A new stage's debut: its news waits for the stage's portrait (logged,
//! so a restart keeps it) and is then posted once: its own words, the news
//! and the portrait on a debut background. When the portrait is given up,
//! the news goes out alone.

use anyhow::Result;
use nosmon_art::{render_debut_png, DEBUT_SIZE};

use super::action_picture::{with_picture, ActionPicture};
use super::portraits::style_suffix;
use super::Bot;
use crate::clock::wall_now;
use crate::entry::Entry;
use crate::portrait::portrait_path;
use crate::portrait_book::Portrait;

impl Bot {
    /// The news of monster `id` reaching `stage` can wait for its portrait:
    /// portraits are on and this one was not given up.
    pub(crate) fn debut_can_wait(&self, id: &str, stage: &str) -> bool {
        self.portrait_work.maker.is_some() && !self.world.portraits.given_up(id, stage)
    }

    /// Logs `news` of monster `id` reaching `stage` as waiting for its
    /// portrait, and asks for the portrait (shown at once when made).
    pub(crate) fn wait_debut(&mut self, id: &str, stage: &str, news: &str) -> Result<()> {
        self.record(Entry::DebutWaiting {
            monster: id.to_owned(),
            stage: stage.to_owned(),
            text: news.to_owned(),
        })?;
        self.want_portrait(id, true);
        self.show_ready_debut(id)
    }

    /// Posts the waiting news of monster `id` when its portrait is made,
    /// or alone when making it was given up.
    pub(crate) fn show_ready_debut(&mut self, id: &str) -> Result<()> {
        let Some(d) = self.world.portraits.debut(id).cloned() else {
            return Ok(());
        };
        if self.world.portraits.given_up(id, &d.stage) {
            return self.show_debut(id, &d.stage, &d.text, false);
        }
        let current = |p: &Portrait| p.look.ends_with(&style_suffix());
        if !self.world.portraits.get(id, &d.stage).is_some_and(current) {
            return Ok(());
        }
        self.show_debut(id, &d.stage, &d.text, true)
    }

    /// Posts `news` of monster `id` reaching `stage` once: with `pictured`,
    /// its words, the news and the debut picture; else the news alone.
    fn show_debut(&mut self, id: &str, stage: &str, news: &str, pictured: bool) -> Result<()> {
        self.record(Entry::DebutShown {
            monster: id.to_owned(),
            stage: stage.to_owned(),
        })?;
        let Some(m) = self.world.monsters.get(id).map(|e| e.monster.clone()) else {
            return Ok(());
        };
        let room = m.current_room().to_owned();
        if self.room_blocked(&room) {
            return Ok(());
        }
        let picture = if pictured {
            self.debut_picture(id, &m, stage)
        } else {
            None
        };
        let mut text = news.to_owned();
        if picture.is_some() {
            if let Some(line) = nosmon_core::portrait_voice::portrait_line(&m, wall_now()) {
                text = format!("{line}\n{text}");
            }
        }
        let (text, tags) = with_picture(&text, picture);
        let keys = self.voice_keys(id);
        self.post_tagged(&keys, &room, &text, tags)
    }

    /// The portrait of monster `id` at `stage` on the debut background,
    /// uploaded; the plain portrait when that fails.
    fn debut_picture(
        &mut self,
        id: &str,
        m: &nosmon_core::monster::Monster,
        stage: &str,
    ) -> Option<ActionPicture> {
        let p = self.world.portraits.get(id, stage)?.clone();
        let plain = ActionPicture {
            url: p.url.clone(),
            sha256: p.sha256.clone(),
            size: nosmon_art::PORTRAIT_SIZE,
        };
        let Ok(png) = std::fs::read(portrait_path(&self.config.data_dir, &p.sha256)) else {
            return Some(plain);
        };
        let made = render_debut_png(&png, &m.genome, m.stage)
            .map_err(anyhow::Error::from)
            .and_then(|debut| {
                let keys = self.monster_keys(id);
                self.blossom.upload_png(&keys, &debut, wall_now())
            });
        match made {
            Ok(desc) => Some(ActionPicture {
                url: desc.url,
                sha256: desc.sha256,
                size: DEBUT_SIZE,
            }),
            Err(e) => {
                tracing::warn!(monster = id, "debut picture: {e:#}");
                Some(plain)
            }
        }
    }
}
