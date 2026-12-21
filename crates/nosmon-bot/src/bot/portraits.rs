//! Portraits: when a monster hatches, grows up or becomes an elder (and,
//! for monsters that had none, one by one after start), a portrait of its
//! stage is made on a worker thread, uploaded and logged. A new stage's
//! news waits for its portrait (logged, so a restart keeps it) and is then
//! posted once: its own words, the news and the portrait on a debut
//! background. A backfill is not posted. Once hatched, a monster is only
//! ever shown by a portrait, never by the drawing.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use anyhow::Result;
use nosmon_art::{render_debut_png, Stage, DEBUT_SIZE};
use tokio::sync::mpsc::UnboundedSender;

use super::action_picture::{with_picture, ActionPicture};
use super::Bot;
use crate::art::{look_key, render_monster_png};
use crate::blossom::BlobDescriptor;
use crate::clock::wall_now;
use crate::entry::Entry;
use crate::portrait::{portrait_path, PortraitMaker, PORTRAIT_STYLE};
use crate::portrait_book::Portrait;
use crate::portrait_queue::{AfterFailure, PortraitJob, PortraitQueue};

/// A finished job: the portrait PNG and where it was uploaded.
type Made = (PortraitJob, Result<(Vec<u8>, BlobDescriptor)>);

pub struct PortraitWork {
    /// `None`: portraits are off.
    maker: Option<Arc<dyn PortraitMaker>>,
    queue: PortraitQueue,
    done_tx: Sender<Made>,
    done_rx: Receiver<Made>,
    /// Told when a job has finished.
    waker: Option<UnboundedSender<()>>,
}

impl Default for PortraitWork {
    fn default() -> Self {
        let (done_tx, done_rx) = channel();
        PortraitWork {
            maker: None,
            queue: PortraitQueue::default(),
            done_tx,
            done_rx,
            waker: None,
        }
    }
}

/// Stage name a portrait is kept under; `None` for an egg (no portrait).
pub(crate) fn portrait_stage(stage: Stage) -> Option<&'static str> {
    match stage {
        Stage::Egg => None,
        Stage::Larva => Some("larva"),
        Stage::Adult => Some("adult"),
        Stage::Elder => Some("elder"),
    }
}

impl Bot {
    /// Turns portraits on with `maker`, or off with `None`.
    pub fn set_portrait_maker(&mut self, maker: Option<Arc<dyn PortraitMaker>>) {
        self.portrait_work.maker = maker;
    }

    /// True while a portrait is being made.
    pub fn portrait_running(&self) -> bool {
        self.portrait_work.queue.running().is_some()
    }

    pub(crate) fn set_portrait_waker(&mut self, waker: UnboundedSender<()>) {
        self.portrait_work.waker = Some(waker);
    }

    /// The portrait shown for monster `id` now: (sha256, PNG) of its
    /// current stage's portrait when the file is at hand.
    pub(crate) fn shown_portrait(&self, id: &str) -> Option<(String, Vec<u8>)> {
        let m = &self.world.monsters.get(id)?.monster;
        self.stage_portrait(id, m.stage)
    }

    /// (sha256, PNG) of monster `id`'s portrait at `stage`.
    pub(crate) fn stage_portrait(&self, id: &str, stage: Stage) -> Option<(String, Vec<u8>)> {
        let p = self.world.portraits.get(id, portrait_stage(stage)?)?;
        let png = std::fs::read(portrait_path(&self.config.data_dir, &p.sha256)).ok()?;
        Some((p.sha256.clone(), png))
    }

    /// URL of the portrait shown for monster `id` at `stage`: that stage's,
    /// else the newest earlier one; empty when there is none.
    pub(crate) fn newest_portrait_url(&self, id: &str, stage: Stage) -> String {
        [Stage::Elder, Stage::Adult, Stage::Larva]
            .into_iter()
            .filter(|s| *s <= stage)
            .filter_map(portrait_stage)
            .find_map(|s| self.world.portraits.get(id, s))
            .map(|p| p.url.clone())
            .unwrap_or_default()
    }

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
    fn show_ready_debut(&mut self, id: &str) -> Result<()> {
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

    /// Asks for the portrait of monster `id`'s current stage. `announce`:
    /// it is a new stage, shown in the room when done.
    pub(crate) fn want_portrait(&mut self, id: &str, announce: bool) {
        if self.portrait_work.maker.is_none() {
            return;
        }
        let Some(m) = self.world.monsters.get(id).map(|e| &e.monster) else {
            return;
        };
        let Some(stage) = portrait_stage(m.stage) else {
            return;
        };
        let look = portrait_look(&look_key(m));
        let book = &self.world.portraits;
        let current = |p: &Portrait| p.look.ends_with(&style_suffix());
        if book.get(id, stage).is_some_and(current) || book.given_up(id, stage) {
            return;
        }
        self.portrait_work.queue.want(PortraitJob {
            monster: id.to_owned(),
            stage: stage.to_owned(),
            look,
            announce,
        });
    }

    /// Asks for every missing portrait (backfill, not shown in rooms) and
    /// starts the next job. Called on each tick.
    pub(crate) fn pump_portraits(&mut self) -> Result<()> {
        if self.portrait_work.maker.is_none() {
            return Ok(());
        }
        let ids: Vec<String> = self.world.monsters.keys().cloned().collect();
        for id in &ids {
            let waiting = self.world.portraits.debut(id).is_some();
            self.want_portrait(id, waiting);
            self.show_ready_debut(id)?;
        }
        self.start_portrait()
    }

    fn start_portrait(&mut self) -> Result<()> {
        let Some(maker) = self.portrait_work.maker.clone() else {
            return Ok(());
        };
        let Some(job) = self.portrait_work.queue.start(wall_now()) else {
            return Ok(());
        };
        let drawing = match self.world.monsters.get(&job.monster) {
            Some(e) => render_monster_png(&e.monster)?,
            None => {
                self.portrait_work.queue.done();
                return Ok(());
            }
        };
        let keys = self.monster_keys(&job.monster);
        let blossom = self.blossom.clone();
        let (tx, waker) = (
            self.portrait_work.done_tx.clone(),
            self.portrait_work.waker.clone(),
        );
        tracing::info!(monster = %job.monster, stage = %job.stage, "making a portrait");
        std::thread::spawn(move || {
            let made = maker.make(&drawing).and_then(|png| {
                let desc = blossom.upload_png(&keys, &png, wall_now())?;
                Ok((png, desc))
            });
            let _ = tx.send((job, made));
            if let Some(w) = waker {
                let _ = w.send(());
            }
        });
        Ok(())
    }

    /// Takes a finished job: logs and shows it, or notes the failure.
    pub(crate) fn finish_portraits(&mut self) -> Result<()> {
        while let Ok((job, made)) = self.portrait_work.done_rx.try_recv() {
            match made {
                Ok((png, desc)) => {
                    self.portrait_work.queue.done();
                    self.portrait_made(&job, &png, desc)?;
                }
                Err(e) => {
                    tracing::warn!(monster = %job.monster, stage = %job.stage, "portrait failed: {e:#}");
                    if let Some((job, AfterFailure::GiveUp)) =
                        self.portrait_work.queue.failed(wall_now())
                    {
                        self.record(Entry::PortraitGaveUp {
                            monster: job.monster.clone(),
                            stage: job.stage.clone(),
                            look: job.look,
                        })?;
                        self.show_ready_debut(&job.monster)?;
                    }
                }
            }
        }
        self.start_portrait()
    }

    fn portrait_made(&mut self, job: &PortraitJob, png: &[u8], desc: BlobDescriptor) -> Result<()> {
        let path = portrait_path(&self.config.data_dir, &desc.sha256);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&path, png)?;
        self.record(Entry::Portrait {
            monster: job.monster.clone(),
            stage: job.stage.clone(),
            look: job.look.clone(),
            sha256: desc.sha256.clone(),
            url: desc.url.clone(),
        })?;
        let Some(m) = self
            .world
            .monsters
            .get(&job.monster)
            .map(|e| e.monster.clone())
        else {
            return Ok(());
        };
        if portrait_stage(m.stage) != Some(job.stage.as_str()) {
            return Ok(());
        }
        self.publish_profile(&job.monster)?;
        self.publish_state(&job.monster)?;
        self.show_ready_debut(&job.monster)
    }

    /// Downloads portraits whose file is missing (after restoring a backup
    /// elsewhere) on a background thread.
    pub(crate) fn restore_portrait_files(&self) {
        let dir = self.config.data_dir.clone();
        let missing: Vec<(String, String)> = self
            .world
            .portraits
            .all()
            .filter(|p| !portrait_path(&dir, &p.sha256).exists())
            .map(|p| (p.sha256.clone(), p.url.clone()))
            .collect();
        if missing.is_empty() {
            return;
        }
        std::thread::spawn(move || {
            for (sha, url) in missing {
                if let Err(e) = crate::portrait::fetch_portrait(&dir, &sha, &url) {
                    tracing::warn!(%url, "portrait restore failed: {e:#}");
                }
            }
        });
    }
}

/// Look key of a portrait: the drawing's look plus the prompt style, so a
/// changed prompt makes every portrait again (quietly, as a backfill).
fn portrait_look(look: &str) -> String {
    format!("{look}{}", style_suffix())
}

fn style_suffix() -> String {
    format!("|style:{PORTRAIT_STYLE}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_portrait_look_carries_the_prompt_style() {
        let look = portrait_look("abc");
        assert!(look.starts_with("abc|style:"));
        assert!(look.ends_with(&style_suffix()));
        assert!(!"abc".ends_with(&style_suffix()));
    }
}
