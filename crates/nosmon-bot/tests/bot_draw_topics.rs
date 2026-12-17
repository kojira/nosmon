//! R from the messages of the minute after the deadline; large bodies,
//! a slow embedder and a failing Blossom do not stall the game loop.

mod common;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use nosmon_art::Element;
use nosmon_bot::entry::Entry;
use nosmon_bot::topic_queue::{clip, MAX_TOPIC_CHARS};
use nosmon_core::clock::MINUTE;
use nosmon_core::naming::{combine_r, parse_event_id};
use nosmon_core::topic::TopicScorer;
use nostr_sdk::prelude::*;

use common::kit::Kit;

fn born_r(k: &Kit, room: &str) -> Option<String> {
    k.bot
        .db
        .entries()
        .unwrap()
        .into_iter()
        .find_map(|e| match e {
            Entry::Born { room: r, r: rr, .. } if r == room => Some(rr),
            _ => None,
        })
}

fn open_naming(k: &mut Kit) -> (String, Keys) {
    let owner = k.old_user();
    let room = k.room(&owner);
    for i in 0..3 {
        k.say(&owner, &room, &format!("{i}"));
    }
    let doctor = k.bot.doctor.public_key();
    k.tell(&owner, &room, &doctor, "たねまき");
    k.tell(&owner, &room, &doctor, "なづけ ミケ");
    // Two names, so there is a draw.
    let other = k.old_user();
    k.say(&other, &room, "こんにちは");
    k.tell(&other, &room, &doctor, "なづけ タマ");
    (room, owner)
}

#[test]
fn r_hashes_sorted_ids_of_the_window() {
    let mut k = Kit::new();
    let (room, owner) = open_naming(&mut k);
    k.advance(11 * MINUTE);
    let fresh = Keys::generate();
    let ids: Vec<String> = [&owner, &owner, &fresh]
        .iter()
        .map(|w| k.say(w, &room, "どうなる").id.to_hex())
        .collect();
    k.advance(30);
    assert!(born_r(&k, &room).is_none(), "window still open");
    k.advance(MINUTE);
    // Every message in the window is part of R.
    let raw: Vec<[u8; 32]> = ids.iter().map(|i| parse_event_id(i).unwrap()).collect();
    assert_eq!(born_r(&k, &room).unwrap(), hex::encode(combine_r(&raw)));
    let born = k
        .posts()
        .into_iter()
        .find(|e| e.content.contains("決まったぞい"))
        .unwrap();
    // The announcement stays plain: no hashes or event ids.
    assert!(!born.content.contains(&ids[0]), "{}", born.content);
}

#[test]
fn r_window_moves_to_the_first_later_message() {
    let mut k = Kit::new();
    let (room, owner) = open_naming(&mut k);
    k.advance(11 * MINUTE);
    k.advance(30 * MINUTE);
    assert!(born_r(&k, &room).is_none(), "nothing said yet");
    let first = k.say(&owner, &room, "おそくなった").id.to_hex();
    k.advance(30);
    let second = k.say(&owner, &room, "まだかな").id.to_hex();
    k.advance(MINUTE);
    let raw: Vec<[u8; 32]> = [first, second]
        .iter()
        .map(|i| parse_event_id(i).unwrap())
        .collect();
    assert_eq!(born_r(&k, &room).unwrap(), hex::encode(combine_r(&raw)));
}

struct Slow;
impl TopicScorer for Slow {
    fn score(&self, _: &str) -> Vec<(Element, f32)> {
        std::thread::sleep(Duration::from_millis(300));
        vec![(Element::Water, 1.0)]
    }
}

#[test]
fn slow_embedder_and_large_bodies_do_not_stall() {
    let mut k = Kit::with(Box::new(Slow));
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let huge = "あ".repeat(200_000);
    assert_eq!(clip(&huge).chars().count(), MAX_TOPIC_CHARS);
    let users: Vec<Keys> = (0..20).map(|_| k.old_user()).collect();
    let start = Instant::now();
    for u in &users {
        k.say(u, &room, &huge);
    }
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "{:?}",
        start.elapsed()
    );
    assert!(k.bot.topics_pending() > 0, "scored in the background");
    let deadline = Instant::now() + Duration::from_secs(20);
    while k.bot.topics_pending() > 0 {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(100));
        k.bot.drain_topics().unwrap();
    }
    let water = k.bot.world.monsters[&id].monster.types.get(Element::Water);
    assert!(water > 0.0);
    // A full queue falls back to the keyword dictionary right away.
    let start = Instant::now();
    for i in 0..100 {
        k.say(&users[i % 20], &room, &format!("雨 {i}"));
    }
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn failed_upload_is_not_retried_for_30_minutes() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let mpk = k.monster_pk(&id);
    let tries = k.uploads.load(Ordering::SeqCst);
    assert!(tries >= 1, "tried once at birth");
    let (a, b) = (k.old_user(), k.old_user());
    for (i, who) in [&a, &b, &a, &b].into_iter().enumerate() {
        k.say(who, &room, &format!("{i}"));
    }
    k.advance(40 * MINUTE);
    for (i, who) in [&a, &b, &a, &b].into_iter().enumerate() {
        k.say(who, &room, &format!("{i}"));
    }
    let r = k.tell(&a, &room, &mpk, "あたためる");
    assert!(r[0].contains("あたためた"), "{r:?}");
    // Only the warming picture is tried, not the look picture again.
    assert_eq!(k.uploads.load(Ordering::SeqCst), tries + 1, "no retry yet");
}
