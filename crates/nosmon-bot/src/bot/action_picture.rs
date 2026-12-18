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
use nostr_sdk::prelude::Tag;

use super::Bot;
use crate::art::{render_shown_action_png, shown_look_key, PICTURE_SIZE};
use crate::blossom::{sha256_hex, BlobDescriptor};
use crate::clock::wall_now;
use crate::entry::Entry;

/// Rendering plus uploading may delay a post that cannot wait (the moves
/// after a pickup or a send home) by at most this much; past it the post
/// goes out without a picture. Replies wait in the background instead
/// (see `picture_replies`).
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
    /// Side in pixels (square).
    pub size: u32,
}

impl ActionPicture {
    /// NIP-92 media tag for the URL in the text.
    pub fn imeta(&self) -> Tag {
        let dim = format!("dim {s}x{s}", s = self.size);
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

/// Where the picture for a reply comes from.
pub(crate) enum PictureSource {
    /// Known now (cached, or the same PNG under another key), or not to be
    /// had (unknown monster, upload failed a moment ago).
    Ready(Option<ActionPicture>),
    /// Rendered but not uploaded yet: `key` is the cache key.
    Upload { key: String, png: Vec<u8> },
}

impl Bot {
    /// The picture of monster `id` (as it looks now) doing `action`, waiting
    /// at most [`ACTION_PICTURE_BUDGET`] for an upload. `None` when it
    /// cannot be had now. Used by posts that cannot wait (moves).
    pub(crate) fn action_picture(&mut self, id: &str, action: Action) -> Option<ActionPicture> {
        let start = Instant::now();
        let (key, png) = match self.find_action_picture(id, action) {
            PictureSource::Ready(p) => return p,
            PictureSource::Upload { key, png } => (key, png),
        };
        let left = ACTION_PICTURE_BUDGET.checked_sub(start.elapsed())?;
        let keys = self.monster_keys(id);
        let uploaded = self
            .blossom
            .upload_png_within(&keys, &png, wall_now(), Some(left));
        self.uploaded_action_picture(id, key, uploaded)
    }

    /// Looks up the picture of monster `id` doing `action`: a logged URL for
    /// the same key or the same PNG, else the PNG to upload.
    pub(crate) fn find_action_picture(&mut self, id: &str, action: Action) -> PictureSource {
        match self.try_find_action_picture(id, action) {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!(monster = id, "action picture: {e:#}");
                PictureSource::Ready(None)
            }
        }
    }

    fn try_find_action_picture(&mut self, id: &str, action: Action) -> Result<PictureSource> {
        let Some(entry) = self.world.monsters.get(id) else {
            return Ok(PictureSource::Ready(None));
        };
        let portrait = self.shown_portrait(id);
        let sha = portrait.as_ref().map(|p| p.0.as_str());
        let key = action_picture_key(&shown_look_key(&entry.monster, sha), action);
        if let Some((sha256, url)) = self.world.action_pictures.get(&key) {
            return Ok(PictureSource::Ready(Some(ActionPicture {
                url: url.clone(),
                sha256: sha256.clone(),
                size: PICTURE_SIZE,
            })));
        }
        if self.action_upload_retry.waiting(id, wall_now()) {
            return Ok(PictureSource::Ready(None));
        }
        let shown = portrait.as_ref().map(|p| p.1.as_slice());
        let png = render_shown_action_png(&entry.monster, shown, action)?;
        let sha256 = sha256_hex(&png);
        if let Some(url) = self.world.action_picture_by_sha(&sha256) {
            let url = url.to_owned();
            self.log_action_picture(id, key, &sha256, &url)?;
            return Ok(PictureSource::Ready(Some(ActionPicture {
                url,
                sha256,
                size: PICTURE_SIZE,
            })));
        }
        Ok(PictureSource::Upload { key, png })
    }

    /// Logs a finished upload under `key`, or notes the failure (warn log,
    /// no new try for [`ACTION_UPLOAD_RETRY_AFTER`]).
    pub(crate) fn uploaded_action_picture(
        &mut self,
        id: &str,
        key: String,
        uploaded: Result<BlobDescriptor>,
    ) -> Option<ActionPicture> {
        match uploaded {
            Ok(desc) => {
                if let Err(e) = self.log_action_picture(id, key, &desc.sha256, &desc.url) {
                    tracing::warn!(monster = id, "action picture: {e:#}");
                    return None;
                }
                Some(ActionPicture {
                    url: desc.url,
                    sha256: desc.sha256,
                    size: PICTURE_SIZE,
                })
            }
            Err(e) => {
                tracing::warn!(monster = id, "action picture upload failed: {e:#}");
                self.action_upload_retry.failed(id, wall_now());
                None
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
