//! E2E over a local MockRelay with throwaway keys and a fast clock:
//! seed → names → draw → egg → warm → hatch → care (incl. refusals) → status.

mod common;

use nosmon_art::Stage;
use nosmon_core::clock::{HOUR, MINUTE};
use nostr_sdk::prelude::*;

use common::harness::{say, tell, Harness};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn seed_name_draw_hatch_care_status() {
    let h = Harness::start().await;
    let c = &h.client;
    let (alice, bob, carol) = (h.old_user(), h.old_user(), h.old_user());
    let room = common::harness::create_room(c, &alice, "room-a").await;
    for i in 0..3 {
        say(c, &alice, &room, &format!("おはよう {i}")).await;
    }
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    // A new account cannot seed.
    let newbie = Keys::generate();
    let ask = tell(c, &newbie, &room, &h.doctor, "たねまき").await;
    let r = h.reply_to(&h.doctor, &ask).await;
    assert!(r.content.contains("もう少しおしゃべり"), "{}", r.content);

    // Seeding and naming.
    let ask = tell(c, &alice, &room, &h.doctor, "たねまき").await;
    let r = h.reply_to(&h.doctor, &ask).await;
    assert!(r.content.contains("なづけ"), "{}", r.content);
    let ask = tell(c, &bob, &room, &h.doctor, "なづけ ぽち").await;
    let r = h.reply_to(&h.doctor, &ask).await;
    assert!(r.content.contains("ぽち"), "{}", r.content);
    let ask = tell(c, &carol, &room, &h.doctor, "なづけ http://x.jp").await;
    let r = h.reply_to(&h.doctor, &ask).await;
    assert!(r.content.contains("URL"), "{}", r.content);
    let ask = tell(c, &carol, &room, &h.doctor, "なづけ たま").await;
    let r = h.reply_to(&h.doctor, &ask).await;
    assert!(r.content.contains("2こ"), "{}", r.content);

    // Deadline → list and H published; next message is R.
    h.advance(31 * MINUTE).await;
    let draw = h
        .wait_for("draw list", |e| e.content.contains("集まった名前"))
        .await;
    assert!(draw.content.contains("ぽち") && draw.content.contains("たま"));
    // Proposers are mentioned (nostr:npub + p tag), never shown as hex.
    assert!(draw.content.contains("nostr:npub1"), "{}", draw.content);
    let mentioned = draw
        .tags
        .iter()
        .filter(|t| t.as_slice().first().map(String::as_str) == Some("p"))
        .count();
    assert!(mentioned >= 2, "{:?}", draw.tags);
    say(c, &bob, &room, "どっちになるかな").await;
    let born = h
        .wait_for("born", |e| e.content.contains("たまごが生まれた"))
        .await;
    assert!(!born.content.contains("R = "), "{}", born.content);
    let id = h.monster_id();
    let mpk = h.monster_pk(&id);
    let profile = h
        .wait_for("kind 0", |e| e.kind == Kind::Metadata && e.pubkey == mpk)
        .await;
    let meta: serde_json::Value = serde_json::from_str(&profile.content).unwrap();
    assert_eq!(meta["bot"], true);
    assert!(meta["picture"].as_str().unwrap().ends_with(".png"));
    let state = h
        .wait_for("state", |e| {
            e.kind == Kind::Custom(30831) && e.pubkey == mpk
        })
        .await;
    assert_eq!(state.tags.identifier(), Some(id.clone()));
    assert!(state.tags.event_ids().any(|e| e.to_hex() == room));
    assert!(h.blossom.lock().unwrap().uploaders.contains(&mpk.to_hex()));

    // Egg: feeding is refused, warming works once the room is lively.
    let ask = tell(c, &alice, &room, &mpk, "ごはん").await;
    let r = h.reply_to(&mpk, &ask).await;
    assert!(r.content.contains("たまご"), "{}", r.content);
    let ask = tell(c, &alice, &room, &mpk, "あたためる").await;
    let r = h.reply_to(&mpk, &ask).await;
    assert!(
        r.content.contains("おしゃべりしてから"),
        "not lively yet: {}",
        r.content
    );
    h.liven(&room, &alice, &bob).await;
    let ask = tell(c, &alice, &room, &mpk, "あたためる").await;
    let r = h.reply_to(&mpk, &ask).await;
    assert!(r.content.contains("あたためた"), "{}", r.content);

    // Hatch.
    for _ in 0..4 {
        h.advance(12 * HOUR).await;
        say(c, &bob, &room, "げんきかな").await;
    }
    h.wait_for("hatched", |e| e.content.contains("たまごがかえった"))
        .await;
    assert_eq!(
        h.bot.lock().unwrap().world.monsters[&id].monster.stage,
        Stage::Larva
    );

    // Care accepted, then refused by the room cooldown.
    h.liven(&room, &alice, &bob).await;
    let ask = tell(c, &carol, &room, &mpk, "ごはん さかな").await;
    let r = h.reply_to(&mpk, &ask).await;
    assert!(r.content.contains("ごはんを食べた"), "{}", r.content);
    let ask = tell(c, &bob, &room, &mpk, "あそぶ").await;
    let r = h.reply_to(&mpk, &ask).await;
    assert!(r.content.contains("ひと休み"), "{}", r.content);

    let ask = tell(c, &bob, &room, &mpk, "ステータス").await;
    let r = h.reply_to(&mpk, &ask).await;
    assert!(r.content.contains("おなか"), "{}", r.content);
    h.stop();
}
