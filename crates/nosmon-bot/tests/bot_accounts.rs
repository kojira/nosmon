//! Account age and speech times come from receipt, not `created_at`.

mod common;

use nosmon_core::clock::{DAY, HOUR, MINUTE};
use nostr_sdk::prelude::*;

use common::kit::Kit;

#[test]
fn backdated_messages_from_many_accounts_do_not_count() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let mpk = k.monster_pk(&id);
    k.advance(HOUR);

    // Five fresh accounts, each backdating a message by 30 days.
    let fakes: Vec<Keys> = (0..5).map(|_| Keys::generate()).collect();
    for f in &fakes {
        k.feed(&Kit::message(
            f,
            &room,
            "むかしから いるよ",
            -30 * DAY as i64,
        ));
        k.feed(&Kit::message(f, &room, "ほんとだよ", -30 * DAY as i64));
    }
    for f in &fakes {
        let pk = f.public_key().to_hex();
        let first = k.bot.db.first_seen(&pk).unwrap().unwrap();
        assert!(first + MINUTE > k.now(), "first seen is receipt time");
        assert_eq!(k.bot.db.speech_count(&room, &pk, 0).unwrap(), 0, "skewed");
    }
    // They cannot warm the egg: the room is not lively for them.
    let r = k.tell(&fakes[0], &room, &mpk, "あたためる");
    assert!(r[0].contains("いま0人／2人"), "{r:?}");

    // On time, but fresh accounts: speech is kept, liveliness ignores them.
    for f in &fakes {
        k.say(f, &room, "いまきたよ");
        k.say(f, &room, "よろしく");
    }
    let r = k.tell(&fakes[1], &room, &mpk, "あたためる");
    assert!(r[0].contains("いま0人／2人"), "{r:?}");
    let doctor = k.bot.doctor.public_key();
    let other = k.room(&fakes[0]);
    for i in 0..3 {
        k.say(&fakes[0], &other, &format!("{i}"));
    }
    let r = k.tell(&fakes[0], &other, &doctor, "たねまき");
    assert!(r[0].contains("7日たってから"), "{r:?}");
}

#[test]
fn speakers_count_only_if_they_spoke_before_the_window() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let mpk = k.monster_pk(&id);
    k.advance(HOUR);
    // Old accounts that never spoke here before: their chat now is not
    // enough, since "spoke before" means before the 30-minute window.
    let (a, b) = (k.old_user(), k.old_user());
    for (i, who) in [&a, &b, &a, &b].into_iter().enumerate() {
        k.say(who, &room, &format!("はじめて {i}"));
    }
    let r = k.tell(&a, &room, &mpk, "あたためる");
    assert!(r[0].contains("いま0人／2人"), "{r:?}");
    k.advance(40 * MINUTE);
    for (i, who) in [&a, &b, &a, &b].into_iter().enumerate() {
        k.say(who, &room, &format!("また {i}"));
    }
    let r = k.tell(&a, &room, &mpk, "あたためる");
    assert!(r[0].contains("たまごをあたためた"), "{r:?}");
}

#[test]
fn history_backdating_only_counts_in_bootstrap_rooms() {
    let mut k = Kit::new();
    let (old, fresh) = (Keys::generate(), Keys::generate());
    let lab = k.lab.clone();
    let room = hex::encode(Keys::generate().public_key().to_bytes());
    let past = |who: &Keys, r: &str| Kit::message(who, r, "むかし", -10 * DAY as i64);
    // First import of the lab (a bootstrap room) during bootstrap: trusted.
    let lab_hist = vec![past(&old, &lab), past(&old, &lab)];
    k.bot.ingest_history(&lab, &lab_hist).unwrap();
    let pk = old.public_key().to_hex();
    let first = k.bot.db.first_seen(&pk).unwrap().unwrap();
    assert!(first + 9 * DAY < k.now());
    assert_eq!(k.bot.db.speech_count(&lab, &pk, 0).unwrap(), 2);
    // A new, unlisted room: speech kept at created_at, age not trusted.
    let hist = vec![
        past(&fresh, &room),
        past(&fresh, &room),
        past(&fresh, &room),
    ];
    k.bot.ingest_history(&room, &hist).unwrap();
    let pk = fresh.public_key().to_hex();
    assert!(k.bot.db.first_seen(&pk).unwrap().unwrap() + MINUTE > k.now());
    assert_eq!(k.bot.db.speech_count(&room, &pk, 0).unwrap(), 3);
    // A second import of the same room drops backdated messages.
    let again = vec![past(&fresh, &room), Kit::message(&fresh, &room, "いま", 0)];
    k.bot.ingest_history(&room, &again).unwrap();
    assert_eq!(k.bot.db.speech_count(&room, &pk, 0).unwrap(), 4);
    // A forged signature is ignored.
    let mut bad = past(&Keys::generate(), &room);
    bad.content = "かきかえ".into();
    let pk = bad.pubkey.to_hex();
    k.bot.ingest_history(&room, &[bad]).unwrap();
    assert!(k.bot.db.first_seen(&pk).unwrap().is_none());
}

#[test]
fn future_dated_messages_are_not_speech() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let room = k.room(&owner);
    k.feed(&Kit::message(&owner, &room, "みらい", 20 * MINUTE as i64));
    k.feed(&Kit::message(
        &owner,
        &room,
        "ちょっとずれ",
        5 * MINUTE as i64,
    ));
    let pk = owner.public_key().to_hex();
    assert_eq!(k.bot.db.speech_count(&room, &pk, 0).unwrap(), 1);
}

#[test]
fn failed_history_fetch_leaves_the_first_import_for_the_retry() {
    let mut k = Kit::new();
    let lab = k.lab.clone();
    let (old, live) = (Keys::generate(), Keys::generate());
    // The fetch failed: nothing is imported, held live events are handled.
    let held = Kit::message(&live, &lab, "いま", 0);
    k.bot.finish_intro(&lab, None, &[held]).unwrap();
    let pk = live.public_key().to_hex();
    assert_eq!(k.bot.db.speech_count(&lab, &pk, 0).unwrap(), 1);
    assert!(!k.bot.db.is_ingested(&lab).unwrap());
    // The retry succeeds and is the first import: created_at is trusted.
    let past = |n| Kit::message(&old, &lab, n, -10 * DAY as i64);
    let hist = vec![past("むかし"), past("むかしむかし")];
    k.bot.finish_intro(&lab, Some(&hist), &[]).unwrap();
    let pk = old.public_key().to_hex();
    let first = k.bot.db.first_seen(&pk).unwrap().unwrap();
    assert!(first + 9 * DAY < k.now(), "trusted on the first import");
    assert_eq!(k.bot.db.speech_count(&lab, &pk, 0).unwrap(), 2);
    assert!(k.bot.db.is_ingested(&lab).unwrap());
}

#[test]
fn bootstrap_rooms_are_watched_from_the_start() {
    use nosmon_bot::bot::Output;
    let mut k = Kit::new();
    let room = "ab".repeat(32);
    let extra = format!("bootstrap_rooms = [\"{room}\"]");
    let config = common::kit::config(k.dir.path(), &k.lab, &k.blossom, &extra);
    let db = nosmon_bot::db::Db::open(&config.db_path()).unwrap();
    let secrets = nosmon_bot::secrets::Secrets::parse(&k.secrets).unwrap();
    k.bot = nosmon_bot::bot::Bot::new(
        config,
        secrets,
        db,
        k.clock.clone(),
        Box::new(nosmon_core::topic::KeywordScorer),
    )
    .unwrap();
    let watched = k.bot.drain().into_iter().find_map(|o| match o {
        Output::Watch { rooms, .. } => Some(rooms),
        _ => None,
    });
    assert!(watched.unwrap().contains(&room));
}
