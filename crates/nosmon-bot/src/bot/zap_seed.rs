//! Seeding paid by a zap: the doctor answers "たねまき" with a zap ask;
//! a verified zap receipt for that ask starts the seeding.

use anyhow::Result;
use nosmon_core::clock::DAY;
use nostr_sdk::prelude::Event;

use super::Bot;
use crate::entry::Entry;
use crate::texts;
use crate::zap::verify_seed_zap;

/// A zap ask can be paid for this long (game time).
pub const SEED_ASK_VALID: u64 = DAY;

impl Bot {
    pub(crate) fn ask_seed_zap(&mut self, room: &str, event: &Event) -> Result<()> {
        if self.zap_provider.is_none() {
            return self.doctor_reply(room, event, &texts::seed_zap_unavailable());
        }
        if let Some(r) = self.room_refusal(room) {
            return self.doctor_reply(room, event, &texts::seed_refused(&r));
        }
        let keys = self.doctor.clone();
        let text = texts::seed_zap_ask(self.config.seed_zap_sats);
        let ask = self.reply_id(&keys, room, event, &text)?;
        let at = self.now();
        self.record(Entry::SeedAsked {
            room: room.to_owned(),
            ask,
            by: event.pubkey.to_hex(),
            at,
        })
    }

    pub(crate) fn handle_zap_receipt(&mut self, receipt: &Event) -> Result<()> {
        let Some(provider) = self.zap_provider else {
            return Ok(());
        };
        let min_msat = self.config.seed_zap_sats.saturating_mul(1000);
        let doctor = self.doctor.public_key();
        let zap = match verify_seed_zap(receipt, &provider, &doctor, min_msat) {
            Ok(z) => z,
            Err(why) => {
                tracing::debug!(id = %receipt.id, ?why, "zap receipt ignored");
                return Ok(());
            }
        };
        let now = self.now();
        let Some(ask) = self.world.seed_asks.get(&zap.ask).cloned() else {
            return Ok(());
        };
        if ask.paid || now > ask.at + SEED_ASK_VALID || self.room_blocked(&ask.room) {
            return Ok(());
        }
        self.record(Entry::SeedZapped {
            ask: zap.ask.clone(),
            sender: zap.sender.to_hex(),
            msat: zap.amount_msat,
            receipt: receipt.id.to_hex(),
        })?;
        if let Some(r) = self.room_refusal(&ask.room) {
            return self.doctor_post(&ask.room, &texts::seed_zap_late(&r));
        }
        self.record(Entry::Seeded {
            room: ask.room.clone(),
            by: zap.sender.to_hex(),
            at: now,
            deadline: now + nosmon_core::naming::NAMING_WINDOW,
        })?;
        let text = format!(
            "{}{}",
            texts::seed_zap_thanks(),
            texts::seeded(&self.config.doctor_name)
        );
        self.doctor_post(&ask.room, &text)
    }
}
