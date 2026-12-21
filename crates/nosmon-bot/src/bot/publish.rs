//! Building and signing outgoing events: replies, room posts, kind 0,
//! the state event (kind 30831) and the picture upload.

use anyhow::Result;
use nosmon_art::Stage;
use nosmon_core::event::state_content;
use nosmon_core::monster::Location;
use nostr_sdk::prelude::{
    Event, EventBuilder, FinalizeEvent, FromBech32, Keys, Kind, PublicKey, Tag, Timestamp,
};
use serde_json::json;

use super::{Bot, Output};
use crate::art::{look_key, render_monster_png};
use crate::blossom::sha256_hex;
use crate::clock::wall_now;
use crate::config::STATE_KIND;
use crate::entry::Entry;
use crate::relay_hint::public_relay_hint;

/// Hourly state refresh (game time).
pub const STATE_REFRESH: u64 = nosmon_core::clock::HOUR;
/// After a failed picture upload, no new try for this long (wall seconds).
pub const UPLOAD_RETRY_AFTER: u64 = 30 * 60;

fn sign(builder: EventBuilder, keys: &Keys) -> Result<Event> {
    sign_at(builder, keys, wall_now())
}

fn sign_at(builder: EventBuilder, keys: &Keys, at: u64) -> Result<Event> {
    Ok(builder
        .custom_created_at(Timestamp::from_secs(at))
        .finalize(keys)?)
}

/// A reply is signed at least one second after the message it answers, so
/// clients that order by `created_at` always show it below that message.
pub(crate) fn reply_time(to: u64, now: u64) -> u64 {
    now.max(to + 1)
}

/// p tags for the `nostr:npub1…` mentions in `text` (NIP-27), except `skip`.
pub(crate) fn mention_tags(text: &str, skip: Option<&PublicKey>) -> Vec<Tag> {
    let mut seen: Vec<PublicKey> = skip.into_iter().copied().collect();
    let mut tags = Vec::new();
    for part in text.split("nostr:").skip(1) {
        let bech: String = part
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        if let Ok(pk) = PublicKey::from_bech32(&bech) {
            if !seen.contains(&pk) {
                seen.push(pk);
                tags.push(Tag::public_key(pk));
            }
        }
    }
    tags
}

impl Bot {
    fn push(&mut self, event: Event) {
        self.out.push(Output::Publish(Box::new(event)));
    }

    /// kind 42 reply: NIP-10 marked e tags (root = room, reply = message) and p.
    pub(crate) fn reply(&mut self, keys: &Keys, room: &str, to: &Event, text: &str) -> Result<()> {
        self.reply_id(keys, room, to, text).map(|_| ())
    }

    /// Like [`Bot::reply`]; returns the reply's event id (hex).
    pub(crate) fn reply_id(
        &mut self,
        keys: &Keys,
        room: &str,
        to: &Event,
        text: &str,
    ) -> Result<String> {
        self.reply_tagged(keys, room, to, text, Vec::new())
    }

    /// Like [`Bot::reply_id`] with `extra` tags (a picture's imeta).
    pub(crate) fn reply_tagged(
        &mut self,
        keys: &Keys,
        room: &str,
        to: &Event,
        text: &str,
        extra: Vec<Tag>,
    ) -> Result<String> {
        let b = EventBuilder::new(Kind::ChannelMessage, text)
            .tag(Tag::custom("e", [room, "", "root"]))
            .tag(Tag::custom("e", [to.id.to_hex().as_str(), "", "reply"]))
            .tag(Tag::public_key(to.pubkey))
            .tags(mention_tags(text, Some(&to.pubkey)))
            .tags(extra);
        let e = sign_at(b, keys, reply_time(to.created_at.as_secs(), wall_now()))?;
        let id = e.id.to_hex();
        self.push(e);
        Ok(id)
    }

    pub(crate) fn doctor_reply(&mut self, room: &str, to: &Event, text: &str) -> Result<()> {
        let keys = self.doctor.clone();
        self.reply(&keys, room, to, text)
    }

    /// kind 42 post in a room (announcements).
    pub(crate) fn post(&mut self, keys: &Keys, room: &str, text: &str) -> Result<()> {
        self.post_tagged(keys, room, text, Vec::new())
    }

    /// Like [`Bot::post`] with `extra` tags (a picture's imeta).
    pub(crate) fn post_tagged(
        &mut self,
        keys: &Keys,
        room: &str,
        text: &str,
        extra: Vec<Tag>,
    ) -> Result<()> {
        let b = EventBuilder::new(Kind::ChannelMessage, text)
            .tag(Tag::custom("e", [room, "", "root"]))
            .tags(mention_tags(text, None))
            .tags(extra);
        let e = sign(b, keys)?;
        self.push(e);
        Ok(())
    }

    pub(crate) fn doctor_post(&mut self, room: &str, text: &str) -> Result<()> {
        let keys = self.doctor.clone();
        self.post(&keys, room, text)
    }

    /// The picture of monster `id`: once hatched, only a portrait (the
    /// current stage's, else the newest earlier one, else none); an egg's
    /// drawing is rendered and uploaded only when the PNG hash is new.
    /// Returns the picture URL (empty when there is none).
    pub(crate) fn ensure_picture(&mut self, id: &str) -> Result<String> {
        let Some(entry) = self.world.monsters.get(id) else {
            return Ok(String::new());
        };
        if entry.monster.stage != Stage::Egg {
            return Ok(self.newest_portrait_url(id, entry.monster.stage));
        }
        let key = look_key(&entry.monster);
        let current = entry.picture.clone();
        if self.looks.get(id) == Some(&key) {
            return Ok(current.map(|p| p.1).unwrap_or_default());
        }
        let fallback = current.clone().map(|p| p.1).unwrap_or_default();
        if self
            .upload_retry_at
            .get(id)
            .is_some_and(|&t| wall_now() < t)
        {
            return Ok(fallback);
        }
        let png = render_monster_png(&entry.monster)?;
        let hash = sha256_hex(&png);
        if let Some((sha, url)) = &current {
            if *sha == hash {
                self.looks.insert(id.to_owned(), key);
                return Ok(url.clone());
            }
        }
        let keys = self.monster_keys(id);
        match self.blossom.upload_png(&keys, &png, wall_now()) {
            Ok(desc) => {
                self.record(Entry::Picture {
                    monster: id.to_owned(),
                    sha256: desc.sha256,
                    url: desc.url.clone(),
                })?;
                self.looks.insert(id.to_owned(), key);
                Ok(desc.url)
            }
            Err(e) => {
                tracing::warn!(monster = id, "picture upload failed: {e:#}");
                self.upload_retry_at
                    .insert(id.to_owned(), wall_now() + UPLOAD_RETRY_AFTER);
                Ok(fallback)
            }
        }
    }

    /// kind 0 of the monster (name, picture, about, bot: true).
    pub(crate) fn publish_profile(&mut self, id: &str) -> Result<()> {
        let picture = self.ensure_picture(id)?;
        let Some(entry) = self.world.monsters.get(id) else {
            return Ok(());
        };
        let name = entry.monster.name.clone();
        let about =
            nosmon_core::text_events::profile_about(&entry.monster, &self.config.doctor_name);
        let content = json!({
            "name": name,
            "picture": picture,
            "about": about,
            "bot": true,
        });
        let keys = self.monster_keys(id);
        let e = sign(
            EventBuilder::new(Kind::Metadata, content.to_string()),
            &keys,
        )?;
        self.push(e);
        Ok(())
    }

    /// Addressable state event (kind 30831, d = monster id).
    pub(crate) fn publish_state(&mut self, id: &str) -> Result<()> {
        let picture = self.ensure_picture(id)?;
        let now = self.now();
        let Some(entry) = self.world.monsters.get(id) else {
            return Ok(());
        };
        let m = entry.monster.clone();
        let room = self.core_room(m.current_room(), now);
        let live = room.liveliness(now, &self.counts_fn(m.current_room(), now));
        let content = state_content(&m, live, &picture, now).to_json();
        let mut b = EventBuilder::new(Kind::Custom(STATE_KIND), content).tag(Tag::identifier(id));
        // At the lab the old home is released: only the lab is tagged.
        if !matches!(m.location, Location::Lab { .. }) {
            b = b.tag(Tag::custom("e", [m.home.as_str()]));
        }
        if let Location::Visiting { room, .. } | Location::Lab { room, .. } = &m.location {
            b = b.tag(Tag::custom("e", [room.as_str(), "", "visiting"]));
        }
        b = b
            .tag(Tag::public_key(self.doctor.public_key()))
            .tag(Tag::hashtag("nosmon"));
        let keys = self.monster_keys(id);
        let e = sign(b, &keys)?;
        let relays = self.state_relays(&m);
        self.out.push(Output::PublishAlso(Box::new(e), relays));
        self.last_state_at.insert(id.to_owned(), now);
        Ok(())
    }

    /// Extra relays for the state event: hints of the rooms the monster is
    /// tied to plus the configured state relays.
    fn state_relays(&self, m: &nosmon_core::monster::Monster) -> Vec<String> {
        let mut v = self.config.state_relays.clone();
        for room in [m.home.as_str(), m.current_room()] {
            let hints = self.db.room_relays(room).unwrap_or_default();
            // Rows stored before hints were checked are filtered here too.
            v.extend(hints.iter().filter_map(|u| public_relay_hint(u)));
        }
        v.sort();
        v.dedup();
        v
    }

    /// Saves the monster snapshot and publishes the state event.
    pub(crate) fn save_and_publish(&mut self, id: &str, cause: &str) -> Result<()> {
        let Some(entry) = self.world.monsters.get(id) else {
            return Ok(());
        };
        let snap = crate::snapshot::MonsterSnap::from_monster(&entry.monster);
        self.record(Entry::State {
            cause: cause.to_owned(),
            snap,
        })?;
        self.publish_state(id)
    }

    pub(crate) fn state_is_stale(&self, id: &str, now: u64) -> bool {
        self.last_state_at
            .get(id)
            .is_none_or(|&t| now >= t + STATE_REFRESH)
    }
}

#[cfg(test)]
mod reply_time_tests {
    use super::reply_time;

    #[test]
    fn a_reply_is_never_at_or_before_the_message() {
        assert_eq!(reply_time(100, 100), 101);
        assert_eq!(reply_time(100, 90), 101);
        assert_eq!(reply_time(100, 105), 105);
    }
}
