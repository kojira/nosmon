//! Replies wait in the background for a slow picture upload (up to
//! 15 seconds) while the bot goes on with other rooms and ticks.

mod common;

use std::time::{Duration, Instant};

use common::kit::Kit;
use common::mock_http::{start_blossom, SharedStore};
use nosmon_art::Stage;
use nosmon_core::clock::HOUR;
use nostr_sdk::prelude::*;

fn has_imeta(e: &Event) -> bool {
    e.tags.iter().any(|t| t.kind() == "imeta")
}

/// A kit on a mock Blossom that answers after `delay`, with a larva in its
/// own room; returns (kit, store, room, monster pubkey, a carer).
fn slow_larva(
    rt: &tokio::runtime::Runtime,
    delay: Duration,
) -> (Kit, SharedStore, String, PublicKey, Keys) {
    let (url, store) = rt.block_on(start_blossom());
    let mut k = Kit::with_blossom(&url);
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    k.advance(49 * HOUR);
    assert_eq!(k.bot.world.monsters[&id].monster.stage, Stage::Larva);
    store.lock().unwrap().delay = delay;
    let (mpk, who) = (k.monster_pk(&id), k.old_user());
    (k, store, room, mpk, who)
}

fn replies<'a>(k: &'a Kit, to: &Event) -> Vec<&'a Event> {
    let id = to.id.to_hex();
    k.posts()
        .into_iter()
        .filter(|e| e.tags.iter().any(|t| t.as_slice().get(1) == Some(&id)))
        .collect()
}

#[test]
fn a_five_second_upload_still_gives_a_pictured_reply_without_holding_the_bot() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (mut k, store, room, mpk, who) = slow_larva(&rt, Duration::from_secs(5));
    let other_owner = k.old_user();
    let other = k.room(&other_owner);
    let uploads = store.lock().unwrap().uploads;
    let start = Instant::now();
    let play = Kit::mention(&who, &room, &mpk, "あそぶ どろあそび");
    k.feed_now(&play);
    assert!(
        start.elapsed() < Duration::from_secs(1),
        "{:?}",
        start.elapsed()
    );
    assert!(replies(&k, &play).is_empty(), "waits for the picture");

    // The same monster spoken to from another room: its reply keeps its place.
    let elsewhere = Kit::mention(&who, &other, &mpk, "すてーたす");
    k.feed_now(&elsewhere);
    assert!(
        replies(&k, &elsewhere).is_empty(),
        "after the earlier reply"
    );

    // Another room's command and a tick are not held up.
    let doctor = k.bot.doctor.public_key();
    let ask = Kit::mention(&who, &other, &doctor, "へるぷ");
    k.feed_now(&ask);
    assert_eq!(replies(&k, &ask).len(), 1);
    k.bot.tick().unwrap();
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "{:?}",
        start.elapsed()
    );

    k.settle();
    assert!(start.elapsed() >= Duration::from_secs(5));
    let r = replies(&k, &play);
    assert_eq!(r.len(), 1);
    assert!(
        r[0].content.contains("どろあそびであそんだ"),
        "{}",
        r[0].content
    );
    assert!(has_imeta(r[0]), "{}", r[0].content);
    assert!(r[0].created_at.as_secs() > play.created_at.as_secs());
    assert_eq!(store.lock().unwrap().uploads, uploads + 1);
    let posted: Vec<String> = k.posts().iter().map(|e| e.id.to_hex()).collect();
    let at = |e: &Event| {
        let reply = replies(&k, e)[0].id.to_hex();
        posted.iter().position(|p| *p == reply).unwrap()
    };
    assert!(at(&play) < at(&elsewhere), "replies kept in command order");
}

#[test]
fn a_twenty_second_upload_gives_up_after_fifteen_and_waits_before_retrying() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (mut k, store, room, mpk, who) = slow_larva(&rt, Duration::from_secs(20));
    let tries = store.lock().unwrap().attempts;
    let start = Instant::now();
    let play = Kit::mention(&who, &room, &mpk, "あそぶ どろあそび");
    k.feed(&play);
    let waited = start.elapsed();
    assert!(
        waited >= Duration::from_secs(14) && waited < Duration::from_secs(19),
        "{waited:?}"
    );
    let r = replies(&k, &play);
    assert_eq!(r.len(), 1);
    assert!(
        r[0].content.contains("どろあそびであそんだ"),
        "{}",
        r[0].content
    );
    assert!(!has_imeta(r[0]) && !r[0].content.contains("http"));
    assert_eq!(store.lock().unwrap().attempts, tries + 1);

    // Within 2 minutes of the failure no new upload is tried.
    let status = Kit::mention(&who, &room, &mpk, "すてーたす");
    k.feed(&status);
    let r = replies(&k, &status);
    assert!(r[0].content.contains("おなか") && !has_imeta(r[0]));
    assert_eq!(store.lock().unwrap().attempts, tries + 1, "no retry yet");
}
