//! Pictures of a monster eating, playing or bathing, attached to the care
//! reply.
//! Each (look, action) is uploaded once and its URL reused from the log.

use std::time::{Duration, Instant};

use anyhow::Result;
use nosmon_art::Action;
use nosmon_core::care::CareOutcome;
use nosmon_core::monster::CareKind;
use nostr_sdk::prelude::Tag;

use super::publish::UPLOAD_RETRY_AFTER;
use super::Bot;
use crate::art::{look_key, render_action_png, PICTURE_SIZE};
use crate::blossom::sha256_hex;
use crate::clock::wall_now;
use crate::entry::Entry;

/// Rendering plus uploading may delay the reply by at most this much;
/// past it the reply goes out without a picture.
pub const ACTION_PICTURE_BUDGET: Duration = Duration::from_secs(2);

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

/// What the care looks like: eating a food group, a snack, a play or a
/// bath. Warming and toilet have no picture.
pub fn care_action(o: &CareOutcome) -> Option<Action> {
    match o.kind {
        CareKind::Feed => Action::from_key(&format!("feed:{}", o.food?)),
        CareKind::Snack => Some(Action::Snack),
        CareKind::Play => Action::from_key(&format!("play:{}", o.play?)),
        CareKind::Bath => Some(Action::Bath),
        CareKind::Warm | CareKind::Toilet => None,
    }
}

/// Cache key: the look key and the action ("…|play:mud").
pub fn action_picture_key(look: &str, action: Action) -> String {
    format!("{look}|{}", action.key())
}

impl Bot {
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
        if self
            .action_upload_retry_at
            .get(id)
            .is_some_and(|&t| wall_now() < t)
        {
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
                self.action_upload_retry_at
                    .insert(id.to_owned(), wall_now() + UPLOAD_RETRY_AFTER);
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
