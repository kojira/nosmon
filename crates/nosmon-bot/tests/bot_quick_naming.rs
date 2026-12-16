//! Quick naming: "しめきり" closes at once, a single name hatches without a
//! draw, the birth post mentions the nosmon, and bare care words reach it.

mod common;

use nosmon_core::clock::MINUTE;
use nostr_sdk::prelude::*;

use common::kit::Kit;

fn seeded(k: &mut Kit) -> (String, Keys, PublicKey) {
    let owner = k.old_user();
    let room = k.room(&owner);
    for i in 0..3 {
        k.say(&owner, &room, &format!("{i}"));
    }
    let doctor = k.bot.doctor.public_key();
    k.tell(&owner, &room, &doctor, "たねまき");
    (room, owner, doctor)
}

fn monster_in(k: &Kit, room: &str) -> Option<String> {
    k.bot
        .world
        .in_room(room)
        .first()
        .map(|e| e.monster.id.clone())
}

#[test]
fn close_with_one_name_hatches_at_once() {
    let mut k = Kit::new();
    let (room, owner, doctor) = seeded(&mut k);
    let r = k.tell(&owner, &room, &doctor, "しめきり");
    assert!(r[0].contains("ひとつも"), "{r:?}");
    k.tell(&owner, &room, &doctor, "なづけ ミケ");
    k.tell(&owner, &room, &doctor, "しめきり");
    let id = monster_in(&k, &room).expect("born without waiting");
    let born = k
        .posts()
        .into_iter()
        .find(|e| e.content.contains("決まったぞい"))
        .expect("birth post")
        .clone();
    let mpk = k.monster_pk(&id);
    let npub = mpk.to_bech32().unwrap();
    assert!(
        born.content.contains(&format!("nostr:{npub}")),
        "{}",
        born.content
    );
    assert!(born.tags.public_keys().any(|p| p == mpk), "{:?}", born.tags);
}

#[test]
fn close_with_two_names_draws_after_a_message() {
    let mut k = Kit::new();
    let (room, owner, doctor) = seeded(&mut k);
    let other = k.old_user();
    k.tell(&owner, &room, &doctor, "なづけ ミケ");
    k.tell(&other, &room, &doctor, "なづけ タマ");
    k.tell(&other, &room, &doctor, "しめきり");
    let list = k
        .posts()
        .into_iter()
        .find(|e| e.content.contains("集まった名前"))
        .expect("list")
        .clone();
    assert_eq!(list.tags.public_keys().count(), 2, "{:?}", list.tags);
    assert!(monster_in(&k, &room).is_none());
    k.say(&owner, &room, "どっちかな");
    k.advance(2 * MINUTE);
    assert!(monster_in(&k, &room).is_some());
}

#[test]
fn bare_care_words_reach_the_room_monster() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let mpk = k.monster_pk(&id);
    let (a, b) = (k.old_user(), k.old_user());
    for (i, who) in [&a, &b, &a, &b].into_iter().enumerate() {
        k.say(who, &room, &format!("やあ {i}"));
    }
    let before = k.posts().len();
    k.say(&a, &room, "あたためる");
    let warmed = k.posts()[before..].iter().any(|e| {
        e.pubkey == mpk && e.content.starts_with("「…") && e.content.contains("あたためた")
    });
    // The egg posts itself: silent words first, then narration.
    assert!(warmed, "bare word warms the egg");
    // Said to the doctor: also goes to the room's nosmon.
    let doctor = k.bot.doctor.public_key();
    k.advance(11 * MINUTE);
    for (i, who) in [&a, &b, &a, &b].into_iter().enumerate() {
        k.say(who, &room, &format!("また {i}"));
    }
    let r = k.tell(&b, &room, &doctor, "あたためる");
    assert!(r.iter().any(|t| t.contains("あたためた")), "{r:?}");
    // Ordinary chat containing the word is not a command.
    let before = k.posts().len();
    k.say(&a, &room, "あたためるのって楽しいね");
    assert!(k.posts()[before..]
        .iter()
        .all(|e| e.pubkey != mpk && !e.content.contains("あたため")));
}
