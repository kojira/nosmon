//! The doctor's dex: the three views, one species, unknown words, the note
//! on a new species and the page picture cache.

mod common;

use common::kit::Kit;
use common::mock_http::start_blossom;
use nosmon_art::Stage;
use nosmon_core::clock::{HOUR, MINUTE};
use nosmon_core::dex::month_day;
use nostr_sdk::prelude::*;

fn imeta_dim(e: &Event) -> Option<String> {
    let t = e.tags.iter().find(|t| t.kind() == "imeta")?;
    t.as_slice()
        .iter()
        .find_map(|v| v.strip_prefix("dim ").map(str::to_owned))
}

/// A larva hatched in its own room after one warming by `carer`.
fn warmed_larva(k: &mut Kit) -> (String, String, Keys) {
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let carer = k.old_user();
    let mpk = k.monster_pk(&id);
    k.tell(&carer, &room, &mpk, "あたためる");
    k.advance(49 * HOUR);
    assert_eq!(k.bot.world.monsters[&id].monster.stage, Stage::Larva);
    (room, id, carer)
}

fn ask(k: &mut Kit, who: &Keys, room: &str, words: &str) -> Event {
    let doctor = k.bot.doctor.public_key();
    let mut r = k.tell_replies(who, room, &doctor, words);
    assert_eq!(r.len(), 1, "{words}");
    r.remove(0)
}

#[test]
fn dex_lists_found_species_by_number_without_keys() {
    let mut k = Kit::new();
    let (room, _, carer) = warmed_larva(&mut k);
    let text = ask(&mut k, &carer, &room, "ずかん").content;
    let today = month_day(k.now());
    assert!(text.starts_with("のすもん図鑑 2/18 種 見つけた"), "{text}");
    assert!(text.contains("No.001 のすたまご（ミケ、r、"), "{text}");
    assert!(
        text.contains(&format!("No.003 まったりっこ（ミケ、r、{today}）")),
        "{text}"
    );
    assert!(
        text.contains("まだ見つかっていない子が 16 種おるぞ。ヒント："),
        "{text}"
    );
    for key in ["egg", "larva", "mellow", "standard"] {
        assert!(!text.contains(key), "{text}");
    }
}

#[test]
fn dex_number_name_and_unknown_word() {
    let mut k = Kit::new();
    let (room, _, carer) = warmed_larva(&mut k);
    let text = ask(&mut k, &carer, &room, "ずかん 3").content;
    assert!(text.starts_with("No.003 まったりっこ\n"), "{text}");
    assert!(text.contains("ゆっくり温められて"), "{text}");
    assert!(
        text.contains("最初に見つかったのは「r」のミケじゃ"),
        "{text}"
    );
    let text = ask(&mut k, &carer, &room, "ずかん ちからもち").content;
    assert!(
        text.starts_with("No.004 ちからもち\nまだ見つかっておらん。ヒント："),
        "{text}"
    );
    let text = ask(&mut k, &carer, &room, "ずかん ねこ").content;
    assert!(text.contains("「ねこ」という子は図鑑におらん"), "{text}");
}

#[test]
fn room_and_personal_views_follow_home_and_care() {
    let mut k = Kit::new();
    let (room, _, carer) = warmed_larva(&mut k);
    let other = k.room(&carer);
    let stranger = k.old_user();

    let text = ask(&mut k, &carer, &room, "ずかん へや").content;
    assert!(
        text.starts_with("この部屋の図鑑 2/18 種 見つけた"),
        "{text}"
    );
    let text = ask(&mut k, &carer, &other, "ずかん room").content;
    assert!(
        text.contains("この部屋の子は、まだ図鑑に載っておらん"),
        "{text}"
    );

    // the egg came before the warming; the larva after it
    let text = ask(&mut k, &carer, &room, "ずかん わたし").content;
    assert!(text.starts_with("おぬしの図鑑 1/18 種 見つけた"), "{text}");
    assert!(text.contains("No.003 まったりっこ"), "{text}");
    assert!(!text.contains("No.001"), "{text}");
    let text = ask(&mut k, &stranger, &room, "ずかん me").content;
    assert!(text.contains("おぬしがお世話した子は、まだ"), "{text}");
}

#[test]
fn a_new_species_is_announced_once_after_the_evolution() {
    let mut k = Kit::new();
    let (room, _, _) = warmed_larva(&mut k);
    let doctor = k.bot.doctor.public_key();
    let room_posts: Vec<&Event> = k
        .posts()
        .into_iter()
        .filter(|e| e.tags.iter().any(|t| t.as_slice().get(1) == Some(&room)))
        .collect();
    let note = room_posts
        .iter()
        .position(|e| e.content == "図鑑に新しい子が載ったぞ！No.003 まったりっこ")
        .expect("note");
    assert_eq!(room_posts[note].pubkey, doctor);
    assert!(
        room_posts[note - 1].content.contains("たまごがかえった"),
        "{}",
        room_posts[note - 1].content
    );

    // a second mellow larva elsewhere: recorded, not announced
    let owner = k.old_user();
    let room2 = k.room(&owner);
    k.hatch(&room2, "タマ");
    k.advance(49 * HOUR);
    let notes = k
        .posts()
        .into_iter()
        .filter(|e| e.content.contains("まったりっこ") && e.pubkey == doctor)
        .count();
    assert_eq!(notes, 1);
    let reaches = k
        .bot
        .world
        .dex
        .reaches
        .keys()
        .filter(|(s, _)| s == "larva-mellow")
        .count();
    assert_eq!(reaches, 2);
}

#[test]
fn dex_page_is_uploaded_once_per_contents() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (url, store) = rt.block_on(start_blossom());
    let mut k = Kit::with_blossom(&url);
    let (room, _, carer) = warmed_larva(&mut k);
    let doctor = k.bot.doctor.public_key().to_hex();
    let before = store.lock().unwrap().uploads;

    let r = ask(&mut k, &carer, &room, "ずかん");
    let pic = r.content.lines().last().unwrap().to_owned();
    assert!(
        pic.starts_with(&url) && pic.ends_with(".png"),
        "{}",
        r.content
    );
    assert_eq!(imeta_dim(&r).as_deref(), Some("768x768"));
    assert_eq!(store.lock().unwrap().uploads, before + 1);
    assert_eq!(store.lock().unwrap().uploaders.last(), Some(&doctor));

    let again = ask(&mut k, &carer, &room, "ずかん");
    assert_eq!(again.content.lines().last().unwrap(), pic);
    assert_eq!(store.lock().unwrap().uploads, before + 1);

    // the room view is its own key; the same PNG reuses the URL
    let r = ask(&mut k, &carer, &room, "ずかん へや");
    assert_eq!(r.content.lines().last().unwrap(), pic);
    assert!(k
        .bot
        .world
        .dex_pictures
        .keys()
        .any(|key| key.starts_with("dex:room|")));
    assert_eq!(store.lock().unwrap().uploads, before + 1);
    // the personal view has fewer species: another page
    let r = ask(&mut k, &carer, &room, "ずかん わたし");
    assert_ne!(r.content.lines().last().unwrap(), pic);
    assert_eq!(store.lock().unwrap().uploads, before + 2);

    // one species card, then a new species changes the page (another
    // asker: five commands a minute each)
    let carer = k.old_user();
    let r = ask(&mut k, &carer, &room, "ずかん 3");
    assert_eq!(imeta_dim(&r).as_deref(), Some("768x768"));
    let owner = k.old_user();
    let room2 = k.room(&owner);
    let id2 = k.hatch(&room2, "タマ");
    for _ in 0..3 {
        let w = k.old_user();
        let mpk = k.monster_pk(&id2);
        k.tell(&w, &room2, &mpk, "あたためる");
        k.advance(11 * MINUTE);
    }
    k.advance(49 * HOUR);
    let n = store.lock().unwrap().uploads;
    let r = ask(&mut k, &carer, &room, "ずかん");
    assert!(r.content.starts_with("のすもん図鑑 3/18"), "{}", r.content);
    assert_ne!(r.content.lines().last().unwrap(), pic);
    assert_eq!(store.lock().unwrap().uploads, n + 1);
}
