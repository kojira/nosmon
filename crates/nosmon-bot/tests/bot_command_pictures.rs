//! Every reply of a monster to a command carries a picture (warming,
//! toilet, rest, outing, help, status), except "not in this room".

mod common;

use common::kit::Kit;
use common::mock_http::start_blossom;
use nosmon_art::{Action, Stage, StatusBars};
use nosmon_bot::bot::{action_picture_key, status_action};
use nosmon_core::clock::{HOUR, MINUTE};
use nosmon_core::monster::Location;
use nostr_sdk::prelude::*;

fn imeta_url(e: &Event) -> Option<String> {
    let t = e.tags.iter().find(|t| t.kind() == "imeta")?;
    t.as_slice()[1].strip_prefix("url ").map(str::to_owned)
}

/// The picture URL on the reply's last line, checked against its imeta tag.
fn picture(e: &Event) -> String {
    let url = imeta_url(e).unwrap_or_else(|| panic!("no imeta: {}", e.content));
    assert_eq!(e.content.lines().last().unwrap(), url, "{}", e.content);
    assert!(url.ends_with(".png"));
    url
}

/// The action key of the picture logged for `url`.
fn key_of(k: &Kit, url: &str) -> String {
    k.bot
        .world
        .action_pictures
        .iter()
        .find(|(_, v)| v.1 == url)
        .map(|(key, _)| key.rsplit('|').next().unwrap().to_owned())
        .expect("logged")
}

/// A kit uploading to a mock Blossom server that runs on `rt`.
fn blossom_kit(rt: &tokio::runtime::Runtime) -> Kit {
    let (url, _store) = rt.block_on(start_blossom());
    Kit::with_blossom(&url)
}

#[test]
fn egg_replies_show_warming_status_rest_and_help() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let mut k = blossom_kit(&rt);
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "タマ");
    assert_eq!(k.bot.world.monsters[&id].monster.stage, Stage::Egg);
    let mpk = k.monster_pk(&id);
    let who = k.old_user();

    let r = k.tell_replies(&who, &room, &mpk, "あたためる");
    assert_eq!(key_of(&k, &picture(&r[0])), "warm");
    let r = k.tell_replies(&who, &room, &mpk, "すてーたす");
    let card = picture(&r[0]);
    let m = k.bot.world.monsters[&id].monster.clone();
    let Action::Status(StatusBars::Egg(w)) = status_action(&m) else {
        panic!("egg card");
    };
    assert_eq!(key_of(&k, &card), format!("status:egg-{w}"));
    // Feeding an egg is refused: it rests.
    k.advance(11 * MINUTE);
    let r = k.tell_replies(&who, &room, &mpk, "ごはん");
    assert_eq!(key_of(&k, &picture(&r[0])), "rest");
    let r = k.tell_replies(&who, &room, &mpk, "へるぷ");
    assert_eq!(key_of(&k, &picture(&r[0])), "help");
}

#[test]
fn larva_replies_and_the_status_card_key() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let mut k = blossom_kit(&rt);
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    k.advance(49 * HOUR);
    let mpk = k.monster_pk(&id);
    let who = k.old_user();

    let r = k.tell_replies(&who, &room, &mpk, "といれ");
    assert_eq!(key_of(&k, &picture(&r[0])), "toilet");
    // Three cares fit, then the room is resting.
    let other = k.old_user();
    k.tell_replies(&other, &room, &mpk, "ごはん");
    k.tell_replies(&other, &room, &mpk, "あそぶ");
    let r = k.tell_replies(&who, &room, &mpk, "おふろ");
    assert!(r[0].content.contains("ひと休み"), "{}", r[0].content);
    assert_eq!(key_of(&k, &picture(&r[0])), "rest");
    // Status: the card key is the look and the rounded bars.
    let r = k.tell_replies(&who, &room, &mpk, "すてーたす");
    let card = picture(&r[0]);
    let m = k.bot.world.monsters[&id].monster.clone();
    let key = action_picture_key(&nosmon_bot::art::look_key(&m), status_action(&m));
    assert_eq!(k.bot.world.action_pictures[&key].1, card);
    let bars = key.rsplit("status:").next().unwrap();
    assert!(bars.split('-').all(|v| v.parse::<u8>().unwrap() % 20 == 0));
    // The same look and bars: the same URL again.
    let r = k.tell_replies(&who, &room, &mpk, "すてーたす");
    assert_eq!(picture(&r[0]), card);
    // An unknown word: help.
    let r = k.tell_replies(&who, &room, &mpk, "ほげほげ");
    assert_eq!(key_of(&k, &picture(&r[0])), "help");
    // Pickup while at home is refused (not from the home's recent speakers
    // here): outing.
    let stranger = Keys::generate();
    let r = k.tell_replies(&stranger, &room, &mpk, "おむかえ");
    assert_eq!(key_of(&k, &picture(&r[0])), "outing");
}

#[test]
fn not_in_this_room_has_no_picture() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let mut k = blossom_kit(&rt);
    let owner = k.old_user();
    let home = k.room(&owner);
    let id = k.hatch(&home, "ミケ");
    let mpk = k.monster_pk(&id);
    let other = k.room(&owner);
    let r = k.tell_replies(&owner, &other, &mpk, "すてーたす");
    assert_eq!(r.len(), 1);
    assert!(r[0].content.contains("いない"), "{}", r[0].content);
    assert!(imeta_url(&r[0]).is_none());
    assert!(!r[0].content.contains(".png"));
}

#[test]
fn lab_pickup_home_post_shows_the_outing() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let mut k = blossom_kit(&rt);
    let owner = k.old_user();
    let home = k.room(&owner);
    let id = k.hatch(&home, "ミケ");
    let mpk = k.monster_pk(&id);
    let (lab, now) = (k.lab.clone(), k.now());
    k.bot.world.monsters.get_mut(&id).unwrap().monster.location = Location::Lab {
        room: lab,
        since: now,
    };
    let bob = k.old_user();
    k.say(&bob, &home, "かえってきて");
    k.tell(&bob, &home, &mpk, "おむかえ");
    let post = k
        .posts()
        .into_iter()
        .filter(|e| e.pubkey == mpk && e.content.contains("おうちに帰ってきた"))
        .cloned()
        .collect::<Vec<_>>();
    let in_room = |e: &&Event, room: &str| {
        e.tags
            .iter()
            .any(|t| t.as_slice().get(1).map(String::as_str) == Some(room))
    };
    // Shown in the room where it was asked for; the lab gets the plain line.
    let here = post.iter().find(|e| in_room(e, &home)).expect("home post");
    assert_eq!(key_of(&k, &picture(here)), "outing");
    let lab = k.lab.clone();
    let there = post.iter().find(|e| in_room(e, &lab)).expect("lab post");
    assert!(imeta_url(there).is_none());
}
