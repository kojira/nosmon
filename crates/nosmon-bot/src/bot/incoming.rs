//! Routing of incoming kind 40/41/42 events.

use anyhow::Result;
use nosmon_core::command::{bare_monster, parse_doctor, DoctorCommand};
use nostr_sdk::prelude::{Event, Kind, PublicKey, ToBech32};

use super::Bot;
use crate::clock::wall_now;
use crate::relay_hint::public_relay_hint;

/// Relay hints kept per room.
const ROOM_RELAYS_MAX: u32 = 3;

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

/// Relay hint (third field) of the room's e tag, when it is a public
/// `wss://` relay (see [`public_relay_hint`]).
pub fn room_hint_of(event: &Event, room: &str) -> Option<String> {
    event
        .tags
        .iter()
        .map(|t| t.as_slice())
        .find(|t| {
            t.first().map(String::as_str) == Some("e") && t.get(1).map(String::as_str) == Some(room)
        })
        .and_then(|t| t.get(2))
        .and_then(|u| public_relay_hint(u))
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
    /// Handles one live event from a relay (signature already checked).
    pub fn handle_event(&mut self, event: &Event) -> Result<()> {
        if !self.db.mark_seen(&event.id.to_hex(), self.now())? {
            return Ok(());
        }
        match event.kind {
            Kind::ChannelCreation => {
                self.db
                    .set_room_creator(&event.id.to_hex(), &event.pubkey.to_hex())?;
                self.db.note_room_name(event)?;
            }
            Kind::ChannelMetadata => self.db.note_room_name(event)?,
            Kind::ChannelMessage => self.handle_message(event)?,
            Kind::ZapReceipt => self.handle_zap_receipt(event)?,
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn note_room_hint(&self, room: &str, event: &Event) {
        if let Some(url) = room_hint_of(event, room) {
            let total = self.config.relay_hints_max;
            let _ = self.db.add_room_relay(room, &url, ROOM_RELAYS_MAX, total);
        }
    }

    fn handle_message(&mut self, event: &Event) -> Result<()> {
        let Some(room) = channel_of(event) else {
            return Ok(());
        };
        if self.room_blocked(&room) || self.is_bot(&event.pubkey) {
            return Ok(());
        }
        self.note_received(&event.pubkey);
        self.note_room_hint(&room, event);
        let author = event.pubkey.to_hex();
        let command = self.is_command(event);
        // Backdated or future-dated messages are not counted as speech.
        if let Some(at) = self.speech_time(event) {
            let row = self.db.record_speech(&room, &author, at, "[]")?;
            if !command {
                self.queue_topic(row, &room, &author, &event.content, at)?;
            }
            self.note_draw_message(&room, event, at)?;
        }

        let doctor = self.doctor.public_key();
        let mentioned = self
            .monster_by_pk
            .iter()
            .find(|(pk, _)| mentions(event, pk))
            .map(|(_, id)| Some(id.clone()));
        let target = if mentioned.is_some() {
            mentioned
        } else if let Some(id) = self.care_word_target(&room, event) {
            // A care word, bare or said to the doctor, goes to the room's nosmon.
            Some(Some(id))
        } else if mentions(event, &doctor) {
            Some(None)
        } else {
            None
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

    /// Mentions the doctor or a monster, or is a bare care word.
    pub(crate) fn is_command(&self, event: &Event) -> bool {
        mentions(event, &self.doctor.public_key())
            || self.monster_by_pk.keys().any(|pk| mentions(event, pk))
            || bare_monster(&event.content).is_some()
    }

    /// The only nosmon in `room` when the message is just a care word
    /// (said to nobody or to the doctor, whose own commands come first).
    fn care_word_target(&self, room: &str, event: &Event) -> Option<String> {
        bare_monster(&event.content)?;
        let to_doctor = mentions(event, &self.doctor.public_key());
        if to_doctor && !matches!(parse_doctor(&event.content), DoctorCommand::Unknown(_)) {
            return None;
        }
        match self.world.in_room(room).as_slice() {
            [only] => Some(only.monster.id.clone()),
            _ => None,
        }
    }
}
