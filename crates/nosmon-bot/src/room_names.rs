//! Room names from kind 40 (creation) and kind 41 (metadata by the
//! creator), for the dex. Only the newest name is kept.

use anyhow::Result;
use nostr_sdk::prelude::{Event, Kind};
use rusqlite::{params, OptionalExtension};

use crate::db::Db;

/// The `name` in a kind 40 / 41 content, trimmed; `None` when empty.
pub fn room_name_of(content: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(content).ok()?;
    let name: String = v.get("name")?.as_str()?.trim().chars().take(40).collect();
    (!name.is_empty()).then_some(name)
}

impl Db {
    /// Keeps `name` for `room` unless a newer one is stored.
    pub fn set_room_name(&self, room: &str, name: &str, at: u64) -> Result<()> {
        self.conn.execute(
            "INSERT INTO room_names (id, name, at) VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET name = ?2, at = ?3 WHERE at <= ?3",
            params![room, name, at as i64],
        )?;
        Ok(())
    }

    pub fn room_name(&self, room: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT name FROM room_names WHERE id = ?1",
                params![room],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Notes the room name in a kind 40, or in a kind 41 by the room's
    /// creator (NIP-28).
    pub fn note_room_name(&self, event: &Event) -> Result<()> {
        let room = match event.kind {
            Kind::ChannelCreation => event.id.to_hex(),
            Kind::ChannelMetadata => {
                let Some(room) = event.tags.event_ids().next().map(|e| e.to_hex()) else {
                    return Ok(());
                };
                let creator = self.room_creator(&room)?;
                if creator.as_deref() != Some(event.pubkey.to_hex().as_str()) {
                    return Ok(());
                }
                room
            }
            _ => return Ok(()),
        };
        match room_name_of(&event.content) {
            Some(name) => self.set_room_name(&room, &name, event.created_at.as_secs()),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use nostr_sdk::prelude::{EventBuilder, FinalizeEvent, Keys, Kind, Tag, Timestamp};

    use super::room_name_of;
    use crate::db::Db;

    #[test]
    fn room_names_come_from_kind_40_and_the_creators_kind_41() {
        assert_eq!(
            room_name_of(r#"{"name":"  雑談  "}"#).as_deref(),
            Some("雑談")
        );
        assert_eq!(room_name_of(r#"{"name":""}"#), None);
        assert_eq!(room_name_of("not json"), None);
        let db = Db::in_memory().unwrap();
        let (owner, other) = (Keys::generate(), Keys::generate());
        let room = EventBuilder::new(Kind::ChannelCreation, r#"{"name":"はじめ"}"#)
            .custom_created_at(Timestamp::from_secs(100))
            .finalize(&owner)
            .unwrap();
        let id = room.id.to_hex();
        db.set_room_creator(&id, &owner.public_key().to_hex())
            .unwrap();
        db.note_room_name(&room).unwrap();
        assert_eq!(db.room_name(&id).unwrap().as_deref(), Some("はじめ"));
        let rename = |who: &Keys, name: &str, at: u64| {
            EventBuilder::new(Kind::ChannelMetadata, format!(r#"{{"name":"{name}"}}"#))
                .tag(Tag::event(room.id))
                .custom_created_at(Timestamp::from_secs(at))
                .finalize(who)
                .unwrap()
        };
        db.note_room_name(&rename(&other, "のっとり", 200)).unwrap();
        assert_eq!(db.room_name(&id).unwrap().as_deref(), Some("はじめ"));
        db.note_room_name(&rename(&owner, "あたらしい", 300))
            .unwrap();
        db.note_room_name(&rename(&owner, "ふるい", 250)).unwrap();
        assert_eq!(db.room_name(&id).unwrap().as_deref(), Some("あたらしい"));
    }
}
