//! Pictures attached to a monster's replies to commands: care (eating,
//! playing, bathing, warming, toilet), refusals (resting), pickup and send
//! home (outing), help and the status card.
//! Each (look, action) is uploaded once and its URL reused from the log.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use anyhow::Result;
use nosmon_art::{bar_step, Action, Stage, StatusBars};
use nosmon_core::care::CareOutcome;
use nosmon_core::monster::{CareKind, Monster};
use nostr_sdk::prelude::{Event, Keys, Tag};

use super::Bot;
use crate::art::{look_key, render_action_png, PICTURE_SIZE};
use crate::blossom::sha256_hex;
use crate::clock::wall_now;
use crate::entry::Entry;

/// Rendering plus uploading may delay the reply by at most this much;
/// past it the reply goes out without a picture.
pub const ACTION_PICTURE_BUDGET: Duration = Duration::from_secs(2);
/// After a failed action picture upload, no new try for this monster for
/// this long (wall seconds). Shorter than the profile picture's wait.
pub const ACTION_UPLOAD_RETRY_AFTER: u64 = 2 * 60;

/// Monster id → wall time before which no action picture upload is tried.
#[derive(Debug, Default)]
pub struct ActionUploadRetry {
    until: HashMap<String, u64>,
}

impl ActionUploadRetry {
    /// True while a failure of `id` is less than
    /// [`ACTION_UPLOAD_RETRY_AFTER`] old at wall time `now`.
    pub fn waiting(&self, id: &str, now: u64) -> bool {
        self.until.get(id).is_some_and(|&t| now < t)
    }

    /// Notes a failed upload of `id` at wall time `now`.
    pub fn failed(&mut self, id: &str, now: u64) {
        self.until
            .insert(id.to_owned(), now + ACTION_UPLOAD_RETRY_AFTER);
    }
}

/// A picture to put at the end of a reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionPicture {
    pub url: String,
    pub sha256: String,
}

impl ActionPicture {
    /// NIP-92 media tag for the URL in the text.
    pub fn imeta(&self) -> Tag {
        let dim = format!("dim {PICTURE_SIZE}x{PICTURE_SIZE}");
        Tag::custom(
            "imeta",
            [
                format!("url {}", self.url),
                "m image/png".to_owned(),
                format!("x {}", self.sha256),
                dim,
            ],
        )
    }
}

/// What the care looks like: eating a food group, a snack, a play, a
/// bath, warming the egg or the toilet.
pub fn care_action(o: &CareOutcome) -> Option<Action> {
    match o.kind {
        CareKind::Feed => Action::from_key(&format!("feed:{}", o.food?)),
        CareKind::Snack => Some(Action::Snack),
        CareKind::Play => Action::from_key(&format!("play:{}", o.play?)),
        CareKind::Bath => Some(Action::Bath),
        CareKind::Warm => Some(Action::Warm),
        CareKind::Toilet => Some(Action::Toilet),
    }
}

/// The status card for `m`: bars rounded to steps of 20 (an egg shows only
/// its warmth).
pub fn status_action(m: &Monster) -> Action {
    let s = &m.status;
    if m.stage == Stage::Egg {
        return Action::Status(StatusBars::Egg(bar_step(s.warmth)));
    }
    Action::Status(StatusBars::Hatched(
        [s.hunger, s.mood, s.clean, s.toilet, s.bond].map(bar_step),
    ))
}

/// `text` with the picture's URL on its last line, and the imeta tag.
pub fn with_picture(text: &str, picture: Option<ActionPicture>) -> (String, Vec<Tag>) {
    match picture {
        Some(p) => (format!("{text}\n{}", p.url), vec![p.imeta()]),
        None => (text.to_owned(), Vec::new()),
    }
}

/// Cache key: the look key and the action ("…|play:mud").
pub fn action_picture_key(look: &str, action: Action) -> String {
    format!("{look}|{}", action.key())
}

impl Bot {
    /// Replies as monster `id` with the picture of it doing `action` (the
    /// reply goes out without one when it cannot be had in time).
    pub(crate) fn reply_pictured(
        &mut self,
        keys: &Keys,
        id: &str,
        room: &str,
        event: &Event,
        text: &str,
        action: Action,
    ) -> Result<()> {
        let picture = self.action_picture(id, action);
        let (text, tags) = with_picture(text, picture);
        self.reply_tagged(keys, room, event, &text, tags)
            .map(|_| ())
    }

    /// The picture of monster `id` (as it looks now) doing `action`. Reuses
    /// a logged URL for the same key or the same PNG; otherwise uploads once
    /// within [`ACTION_PICTURE_BUDGET`]. `None` when it cannot be had now.
    pub(crate) fn action_picture(&mut self, id: &str, action: Action) -> Option<ActionPicture> {
        match self.try_action_picture(id, action) {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!(monster = id, "action picture: {e:#}");
                None
            }
        }
    }

    fn try_action_picture(&mut self, id: &str, action: Action) -> Result<Option<ActionPicture>> {
        let Some(entry) = self.world.monsters.get(id) else {
            return Ok(None);
        };
        let key = action_picture_key(&look_key(&entry.monster), action);
        if let Some((sha256, url)) = self.world.action_pictures.get(&key) {
            return Ok(Some(ActionPicture {
                url: url.clone(),
                sha256: sha256.clone(),
            }));
        }
        if self.action_upload_retry.waiting(id, wall_now()) {
            return Ok(None);
        }
        let start = Instant::now();
        let png = render_action_png(&entry.monster, action)?;
        let sha256 = sha256_hex(&png);
        if let Some(url) = self.world.action_picture_by_sha(&sha256) {
            let url = url.to_owned();
            self.log_action_picture(id, key, &sha256, &url)?;
            return Ok(Some(ActionPicture { url, sha256 }));
        }
        let Some(left) = ACTION_PICTURE_BUDGET.checked_sub(start.elapsed()) else {
            return Ok(None);
        };
        let keys = self.monster_keys(id);
        match self
            .blossom
            .upload_png_within(&keys, &png, wall_now(), Some(left))
        {
            Ok(desc) => {
                self.log_action_picture(id, key, &desc.sha256, &desc.url)?;
                Ok(Some(ActionPicture {
                    url: desc.url,
                    sha256: desc.sha256,
                }))
            }
            Err(e) => {
                tracing::warn!(monster = id, "action picture upload failed: {e:#}");
                self.action_upload_retry.failed(id, wall_now());
                Ok(None)
            }
        }
    }

    fn log_action_picture(&mut self, id: &str, key: String, sha256: &str, url: &str) -> Result<()> {
        self.record(Entry::ActionPicture {
            monster: id.to_owned(),
            key,
            sha256: sha256.to_owned(),
            url: url.to_owned(),
        })
    }
}

#[cfg(test)]
mod retry_tests {
    use super::{ActionUploadRetry, ACTION_UPLOAD_RETRY_AFTER};

    #[test]
    fn a_failed_action_upload_waits_two_minutes_per_monster() {
        assert_eq!(ACTION_UPLOAD_RETRY_AFTER, 120);
        let mut r = ActionUploadRetry::default();
        assert!(!r.waiting("a", 1000));
        r.failed("a", 1000);
        assert!(r.waiting("a", 1000));
        assert!(r.waiting("a", 1119));
        assert!(!r.waiting("a", 1120));
        assert!(!r.waiting("b", 1000));
    }
}
