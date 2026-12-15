//! Routing of incoming kind 40/41/42 events.

use anyhow::Result;
use nosmon_core::topic::skip_topic;
use nosmon_core::types::{element_key, TypeScores};
use nostr_sdk::prelude::{Event, Kind, PublicKey, ToBech32};

use super::Bot;
use crate::clock::wall_now;
use crate::entry::Entry;

/// Channel (kind 40 id) a kind 42 belongs to: the `root` e tag, else the first e tag.
pub fn channel_of(event: &Event) -> Option<String> {
    let es: Vec<&[String]> = event
        .tags
        .iter()
        .map(|t| t.as_slice())
        .filter(|t| t.first().map(String::as_str) == Some("e") && t.len() > 1)
        .collect();
    es.iter()
        .find(|t| t.get(3).map(String::as_str) == Some("root"))
        .or_else(|| es.first())
        .map(|t| t[1].clone())
}

/// True when `pk` is mentioned by a p tag or a `nostr:npub…` in the text.
pub fn mentions(event: &Event, pk: &PublicKey) -> bool {
    if event.tags.public_keys().any(|p| p == *pk) {
        return true;
    }
    pk.to_bech32()
        .map(|npub| event.content.contains(&format!("nostr:{npub}")))
        .unwrap_or(false)
}

impl Bot {
    /// Handles one live event from a relay.
    pub fn handle_event(&mut self, event: &Event) -> Result<()> {
        if !self.db.mark_seen(&event.id.to_hex(), self.now())? {
            return Ok(());
        }
        match event.kind {
            Kind::ChannelCreation => {
                self.db
                    .set_room_creator(&event.id.to_hex(), &event.pubkey.to_hex())?;
            }
            Kind::ChannelMessage => self.handle_message(event)?,
            _ => {}
        }
        Ok(())
    }

    /// Past messages of a room (fetched when the room is first seen): only
    /// who and when are kept. Commands are skipped here and left to the live
    /// subscription so they are answered exactly once.
    pub fn handle_history(&mut self, event: &Event) -> Result<()> {
        if event.kind != Kind::ChannelMessage || self.is_bot(&event.pubkey) {
            return Ok(());
        }
        if self.is_command(event) {
            return Ok(());
        }
        if !self.db.mark_seen(&event.id.to_hex(), self.now())? {
            return Ok(());
        }
        if let Some(room) = channel_of(event) {
            let at = self.clock.game_time_of(event.created_at.as_secs());
            self.db
                .record_speech(&room, &event.pubkey.to_hex(), at, "[]")?;
        }
        Ok(())
    }

    fn handle_message(&mut self, event: &Event) -> Result<()> {
        let Some(room) = channel_of(event) else {
            return Ok(());
        };
        if self.room_blocked(&room) || self.is_bot(&event.pubkey) {
            return Ok(());
        }
        let now = self.now();
        let author = event.pubkey.to_hex();
        let at = self.clock.game_time_of(event.created_at.as_secs()).min(now);
        let points = self.score_topic(&room, &author, event, now)?;
        self.db.record_speech(&room, &author, at, &points)?;

        if self
            .world
            .seedings
            .get(&room)
            .is_some_and(|s| s.draw.is_some())
        {
            self.finish_draw(&room, event)?;
        }

        let doctor = self.doctor.public_key();
        let target = if mentions(event, &doctor) {
            Some(None)
        } else {
            self.monster_by_pk
                .iter()
                .find(|(pk, _)| mentions(event, pk))
                .map(|(_, id)| Some(id.clone()))
        };
        let Some(target) = target else {
            return Ok(());
        };
        if !self.limiter.allow(&author, wall_now()) {
            return Ok(());
        }
        match target {
            None => self.doctor_command(&room, event),
            Some(id) => self.monster_command(&id, &room, event),
        }
    }

    /// Mentions the doctor or a monster.
    fn is_command(&self, event: &Event) -> bool {
        mentions(event, &self.doctor.public_key())
            || self.monster_by_pk.keys().any(|pk| mentions(event, pk))
    }

    /// Topic points for monsters in `room`; returns them as JSON for the
    /// speech row. The text is only borrowed here and never stored.
    fn score_topic(&mut self, room: &str, author: &str, event: &Event, now: u64) -> Result<String> {
        let ids: Vec<String> = self
            .world
            .in_room(room)
            .iter()
            .map(|e| e.monster.id.clone())
            .collect();
        let doctor = self.doctor.public_key();
        let is_command =
            mentions(event, &doctor) || self.monster_by_pk.keys().any(|pk| mentions(event, pk));
        if ids.is_empty() || is_command || skip_topic(&event.content) {
            return Ok("[]".into());
        }
        let mut gained = TypeScores::default();
        self.topic_limiter.apply(
            self.scorer.as_ref(),
            author,
            &event.content,
            now,
            &mut gained,
        );
        let mut pairs = Vec::new();
        for &e in nosmon_art::Element::ALL {
            let pts = gained.get(e);
            if pts <= 0.0 {
                continue;
            }
            pairs.push((element_key(e), pts));
            for id in &ids {
                self.record(Entry::Topic {
                    monster: id.clone(),
                    element: element_key(e).to_owned(),
                    points: pts,
                })?;
            }
        }
        Ok(serde_json::to_string(&pairs)?)
    }
}
