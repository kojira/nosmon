mod common;

use std::sync::atomic::Ordering;

use common::kit::Kit;
use common::mock_http::start_blossom;
use nosmon_art::{Action, PlayKind, Stage};
use nosmon_bot::bot::action_picture_key;
use nosmon_bot::entry::Entry;
use nosmon_bot::world::World;
use nosmon_core::clock::{HOUR, MINUTE};
use nostr_sdk::prelude::*;

fn imeta(e: &Event) -> Option<Vec<String>> {
    e.tags
        .iter()
        .find(|t| t.kind() == "imeta")
        .map(|t| t.as_slice()[1..].to_vec())
}

/// A larva in its own room; returns (kit, room, monster id, a carer).
fn larva(kit: &mut Kit) -> (String, String, Keys) {
    let owner = kit.old_user();
    let room = kit.room(&owner);
    let id = kit.hatch(&room, "ミケ");
    kit.advance(49 * HOUR);
    assert_eq!(kit.bot.world.monsters[&id].monster.stage, Stage::Larva);
    (room, id, kit.old_user())
}

#[test]
fn play_reply_carries_a_picture_that_is_uploaded_once() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (url, store) = rt.block_on(start_blossom());
    let mut k = Kit::with_blossom(&url);
    let (room, id, who) = larva(&mut k);
    let mpk = k.monster_pk(&id);
    let before = store.lock().unwrap().uploads;

    let r = k.tell_replies(&who, &room, &mpk, "あそぶ どろあそび");
    assert_eq!(r.len(), 1);
    let text = &r[0].content;
    assert!(text.contains("どろあそびであそんだ"), "{text}");
    let pic = text.lines().last().unwrap().to_owned();
    assert!(pic.starts_with(&url) && pic.ends_with(".png"), "{text}");
    let tag = imeta(&r[0]).expect("imeta tag");
    assert_eq!(tag[0], format!("url {pic}"));
    assert_eq!(tag[1], "m image/png");
    assert!(tag[2].starts_with("x ") && pic.contains(&tag[2][2..]));
    assert_eq!(tag[3], "dim 512x512");
    assert_eq!(store.lock().unwrap().uploads, before + 1);

    // The same look and play again: same URL, no new upload.
    k.advance(11 * MINUTE);
    let look = nosmon_bot::art::look_key(&k.bot.world.monsters[&id].monster);
    let r = k.tell_replies(&who, &room, &mpk, "あそぶ mud");
    assert_eq!(r[0].content.lines().last().unwrap(), pic);
    assert_eq!(store.lock().unwrap().uploads, before + 1);
    let key = action_picture_key(&look, Action::Play(PlayKind::Mud));
    assert_eq!(k.bot.world.action_pictures[&key].1, pic);

    // Eating and the toilet have their own pictures.
    k.advance(11 * MINUTE);
    let r = k.tell_replies(&who, &room, &mpk, "ごはん さかな");
    let fish = r[0].content.lines().last().unwrap().to_owned();
    assert!(fish.ends_with(".png") && fish != pic, "{}", r[0].content);
    k.advance(11 * MINUTE);
    let r = k.tell_replies(&who, &room, &mpk, "といれ");
    let toilet = r[0].content.lines().last().unwrap().to_owned();
    assert!(imeta(&r[0]).is_some());
    assert!(toilet.ends_with(".png") && toilet != fish && toilet != pic);

    // The cache comes back from the log.
    let w = World::replay(&k.bot.db.entries().unwrap());
    assert_eq!(w.action_pictures, k.bot.world.action_pictures);
    let logged: Vec<Entry> = k.bot.db.entries().unwrap();
    assert!(logged.iter().any(|e| matches!(
        e,
        Entry::Care { play: Some(p), .. } if p == "mud"
    )));
    assert!(logged.iter().any(|e| matches!(
        e,
        Entry::Care { food: Some(f), .. } if f == "fish"
    )));
}

#[test]
fn failed_upload_replies_without_a_picture_and_waits_before_retrying() {
    let mut k = Kit::new();
    let (room, id, who) = larva(&mut k);
    let mpk = k.monster_pk(&id);
    let tries = k.uploads.load(Ordering::SeqCst);
    let r = k.tell_replies(&who, &room, &mpk, "あそぶ たこあげ");
    assert!(
        r[0].content.contains("たこあげであそんだ"),
        "{}",
        r[0].content
    );
    assert!(imeta(&r[0]).is_none());
    assert!(!r[0].content.contains("http"));
    let after_first = k.uploads.load(Ordering::SeqCst);
    assert!(after_first > tries, "tried once");
    k.advance(11 * MINUTE);
    let r = k.tell_replies(&who, &room, &mpk, "あそぶ ボール");
    assert!(r[0].content.contains("ボールあそび"), "{}", r[0].content);
    assert_eq!(
        k.uploads.load(Ordering::SeqCst),
        after_first,
        "no retry yet"
    );
}

#[test]
fn same_png_under_another_key_reuses_its_url() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (url, store) = rt.block_on(start_blossom());
    let mut k = Kit::with_blossom(&url);
    let (room, id, who) = larva(&mut k);
    let mpk = k.monster_pk(&id);
    let m = k.bot.world.monsters[&id].monster.clone();
    let png = nosmon_bot::art::render_action_png(&m, Action::Play(PlayKind::Water)).unwrap();
    let old = "https://cdn.example/old.png".to_owned();
    k.bot.world.apply(&Entry::ActionPicture {
        monster: id.clone(),
        key: "an older look key|play:water".into(),
        sha256: nosmon_bot::blossom::sha256_hex(&png),
        url: old.clone(),
    });
    let before = store.lock().unwrap().uploads;
    let r = k.tell_replies(&who, &room, &mpk, "あそぶ みずあそび");
    assert_eq!(r[0].content.lines().last().unwrap(), old);
    assert_eq!(store.lock().unwrap().uploads, before);
}

#[test]
fn every_food_group_and_play_has_a_picture() {
    use nosmon_core::food::{food_keys, PLAIN_FOOD, UNKNOWN_FOOD};
    let mut foods = food_keys();
    foods.extend([PLAIN_FOOD, UNKNOWN_FOOD]);
    for f in foods {
        assert!(Action::from_key(&format!("feed:{f}")).is_some(), "{f}");
    }
    for p in nosmon_core::play::plays() {
        assert!(
            Action::from_key(&format!("play:{}", p.key)).is_some(),
            "{}",
            p.key
        );
    }
}

#[test]
fn bath_reply_carries_a_picture_reused_for_the_same_look() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (url, store) = rt.block_on(start_blossom());
    let mut k = Kit::with_blossom(&url);
    let (room, id, who) = larva(&mut k);
    let mpk = k.monster_pk(&id);
    let before = store.lock().unwrap().uploads;

    let r = k.tell_replies(&who, &room, &mpk, "おふろ");
    assert_eq!(r.len(), 1);
    let text = &r[0].content;
    assert!(text.contains("おふろに入った"), "{text}");
    let pic = text.lines().last().unwrap().to_owned();
    assert!(pic.starts_with(&url) && pic.ends_with(".png"), "{text}");
    let tag = imeta(&r[0]).expect("imeta tag");
    assert_eq!(tag[0], format!("url {pic}"));
    assert_eq!(tag[3], "dim 512x512");
    assert_eq!(store.lock().unwrap().uploads, before + 1);

    k.advance(11 * MINUTE);
    let look = nosmon_bot::art::look_key(&k.bot.world.monsters[&id].monster);
    let r = k.tell_replies(&who, &room, &mpk, "bath");
    assert_eq!(r[0].content.lines().last().unwrap(), pic);
    assert_eq!(store.lock().unwrap().uploads, before + 1);
    let key = action_picture_key(&look, Action::Bath);
    assert!(key.ends_with("|bath"));
    assert_eq!(k.bot.world.action_pictures[&key].1, pic);
}

/// An egg cannot bathe: the refusal shows it resting, not in a bath.
#[test]
fn bath_for_an_egg_shows_it_resting() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (url, store) = rt.block_on(start_blossom());
    let mut k = Kit::with_blossom(&url);
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "タマ");
    assert_eq!(k.bot.world.monsters[&id].monster.stage, Stage::Egg);
    let mpk = k.monster_pk(&id);
    let who = k.old_user();
    let before = store.lock().unwrap().uploads;
    let r = k.tell_replies(&who, &room, &mpk, "おふろ");
    assert_eq!(r.len(), 1);
    assert!(imeta(&r[0]).is_some());
    let keys: Vec<&String> = k.bot.world.action_pictures.keys().collect();
    assert_eq!(keys.len(), 1);
    assert!(keys[0].ends_with("|rest"), "{keys:?}");
    assert_eq!(store.lock().unwrap().uploads, before + 1);
}
