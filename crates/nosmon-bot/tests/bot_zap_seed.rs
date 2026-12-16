//! Seeding paid by a zap: ask, verified receipt, one use per ask, expiry,
//! and the ask surviving a restart.

mod common;

use nosmon_bot::bot::Bot;
use nosmon_bot::db::Db;
use nosmon_bot::secrets::Secrets;
use nosmon_core::clock::{DAY, HOUR, MINUTE};
use nosmon_core::topic::KeywordScorer;
use nostr_sdk::prelude::*;

use common::kit::{config, Kit};

const INVOICE_21: &str = "lnbc210n1pjexampleinvoicedata";

/// A kit whose bot asks for 21 sats and trusts `provider` for receipts.
fn zap_kit(provider: &Keys) -> Kit {
    let mut k = Kit::new();
    rebuild(&mut k, provider);
    k
}

fn rebuild(k: &mut Kit, provider: &Keys) {
    let c = config(k.dir.path(), &k.lab, &k.blossom, "seed_zap_sats = 21");
    let db = Db::open(&c.db_path()).unwrap();
    let secrets = Secrets::parse(&k.secrets).unwrap();
    let mut bot = Bot::new(c, secrets, db, k.clock.clone(), Box::new(KeywordScorer)).unwrap();
    bot.set_zap_provider(Some(provider.public_key()));
    k.bot = bot;
    k.out.clear();
}

/// Asks the doctor to seed `room`; returns the id of the zap ask reply.
fn ask(k: &mut Kit, who: &Keys, room: &str) -> String {
    let doctor = k.bot.doctor.public_key();
    let r = k.tell(who, room, &doctor, "たねまき");
    assert!(r[0].contains("21 sats"), "{r:?}");
    k.posts()
        .into_iter()
        .rev()
        .find(|e| e.content == r[0])
        .unwrap()
        .id
        .to_hex()
}

fn zap(k: &mut Kit, provider: &Keys, sender: &Keys, ask: &str) -> Event {
    let doctor = k.bot.doctor.public_key().to_hex();
    let req = EventBuilder::new(Kind::ZapRequest, "")
        .tag(Tag::custom("p", [doctor.clone()]))
        .tag(Tag::custom("e", [ask]))
        .tag(Tag::custom("amount", ["21000"]))
        .finalize(sender)
        .unwrap();
    let receipt = EventBuilder::new(Kind::ZapReceipt, "")
        .tag(Tag::custom("p", [doctor]))
        .tag(Tag::custom("e", [ask]))
        .tag(Tag::custom("bolt11", [INVOICE_21]))
        .tag(Tag::custom("description", [req.as_json()]))
        .finalize(provider)
        .unwrap();
    k.feed(&receipt);
    receipt
}

#[test]
fn a_zap_to_the_ask_starts_seeding_without_speech() {
    let provider = Keys::generate();
    let mut k = zap_kit(&provider);
    let owner = Keys::generate();
    let room = k.room(&owner);
    let newcomer = Keys::generate();
    let id = ask(&mut k, &newcomer, &room);
    assert!(!k.bot.world.seedings.contains_key(&room));

    // A receipt signed by someone else does nothing.
    zap(&mut k, &Keys::generate(), &newcomer, &id);
    assert!(!k.bot.world.seedings.contains_key(&room));

    let payer = Keys::generate();
    zap(&mut k, &provider, &payer, &id);
    let s = &k.bot.world.seedings[&room];
    assert_eq!(s.by, payer.public_key().to_hex());
    assert!(k
        .posts()
        .iter()
        .any(|e| e.content.contains("zap ありがとう") && e.content.contains("なづけ")));
}

#[test]
fn an_ask_is_used_once_and_survives_a_restart() {
    let provider = Keys::generate();
    let mut k = zap_kit(&provider);
    let owner = Keys::generate();
    let room = k.room(&owner);
    let id = ask(&mut k, &owner, &room);

    // Restart before the zap: the ask is still known.
    let at = k.now() + MINUTE;
    k.reopen(at);
    rebuild(&mut k, &provider);
    zap(&mut k, &provider, &owner, &id);
    assert!(k.bot.world.seedings.contains_key(&room));

    // The naming is cancelled; zapping the same ask again does nothing.
    k.bot.world.seedings.remove(&room);
    let again = zap(&mut k, &provider, &Keys::generate(), &id);
    assert!(!k.bot.world.seedings.contains_key(&room), "{}", again.id);
    // Even after a restart (replayed from the log).
    k.reopen(k.now() + MINUTE);
    rebuild(&mut k, &provider);
    k.bot.world.seedings.remove(&room);
    zap(&mut k, &provider, &Keys::generate(), &id);
    assert!(!k.bot.world.seedings.contains_key(&room));
}

#[test]
fn an_ask_expires_after_a_day() {
    let provider = Keys::generate();
    let mut k = zap_kit(&provider);
    let owner = Keys::generate();
    let room = k.room(&owner);
    let id = ask(&mut k, &owner, &room);
    k.advance(DAY + HOUR);
    zap(&mut k, &provider, &owner, &id);
    assert!(!k.bot.world.seedings.contains_key(&room));
}

#[test]
fn without_a_provider_seeding_is_refused() {
    let mut k = Kit::new();
    let c = config(k.dir.path(), &k.lab, &k.blossom, "seed_zap_sats = 21");
    let db = Db::open(&c.db_path()).unwrap();
    let secrets = Secrets::parse(&k.secrets).unwrap();
    k.bot = Bot::new(c, secrets, db, k.clock.clone(), Box::new(KeywordScorer)).unwrap();
    let owner = Keys::generate();
    let room = k.room(&owner);
    let doctor = k.bot.doctor.public_key();
    let r = k.tell(&owner, &room, &doctor, "たねまき");
    assert!(r[0].contains("準備ができておらん"), "{r:?}");
}
