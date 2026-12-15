//! E2E guards: per-person command limit, late messages, "とめて" by the
//! room creator, and rebuilding the world from the log.

mod common;

use std::time::Duration;

use nosmon_bot::clock::wall_now;
use nosmon_bot::db::Db;
use nosmon_bot::world::World;
use nosmon_core::clock::{HOUR, MINUTE};
use nostr_sdk::prelude::*;

use common::harness::{create_room, old_user, publish, say, tell, Harness};

fn replies_to(h: &Harness, ids: &[EventId]) -> usize {
    let hex: Vec<String> = ids.iter().map(|i| i.to_hex()).collect();
    h.seen
        .lock()
        .unwrap()
        .iter()
        .filter(|e| {
            e.pubkey == h.doctor
                && e.tags.iter().any(|t| {
                    let s = t.as_slice();
                    s.len() >= 4 && s[0] == "e" && s[3] == "reply" && hex.contains(&s[1])
                })
        })
        .count()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn rate_limit_late_stop_and_replay() {
    let h = Harness::start().await;
    let c = &h.client;
    let (owner, other) = (old_user(c).await, old_user(c).await);
    let room = create_room(c, &owner, "room-c").await;
    say(c, &owner, &room, "はじめまして").await;
    tokio::time::sleep(Duration::from_millis(300)).await;

    // 7 commands within a minute: only 5 are answered.
    let mut ids = Vec::new();
    for _ in 0..7 {
        ids.push(tell(c, &other, &room, &h.doctor, "ずかん").await.id);
    }
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(replies_to(&h, &ids), 5);

    // Only the creator can stop the bot in a room.
    let stranger = old_user(c).await;
    let ask = tell(c, &stranger, &room, &h.doctor, "とめて").await;
    let r = h.reply_to(&h.doctor, &ask).await;
    assert!(r.content.contains("作った人"), "{}", r.content);
    let ask = tell(c, &owner, &room, &h.doctor, "とめて").await;
    let r = h.reply_to(&h.doctor, &ask).await;
    assert!(r.content.contains("動かない"), "{}", r.content);
    let ask = tell(c, &owner, &room, &h.doctor, "ヘルプ").await;
    tokio::time::sleep(Duration::from_millis(800)).await;
    assert_eq!(replies_to(&h, &[ask.id]), 0, "stopped room is ignored");

    // A late care command (sent 20 real minutes ago) gets the late notice.
    let room2 = create_room(c, &owner, "room-d").await;
    for i in 0..3 {
        say(c, &owner, &room2, &format!("こんにちは {i}")).await;
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    let ask = tell(c, &owner, &room2, &h.doctor, "たねまき").await;
    h.reply_to(&h.doctor, &ask).await;
    // `other` used up its commands this minute; someone else names it.
    let namer = old_user(c).await;
    let ask = tell(c, &namer, &room2, &h.doctor, "なづけ おそ").await;
    h.reply_to(&h.doctor, &ask).await;
    h.advance(6 * HOUR + MINUTE).await;
    h.wait_for("draw", |e| e.content.contains("H = ")).await;
    say(c, &owner, &room2, "R になる発言").await;
    h.wait_for("born", |e| e.content.contains("たまごが生まれた"))
        .await;
    let id = h.monster_id();
    let mpk = h.monster_pk(&id);
    let late = EventBuilder::new(
        Kind::ChannelMessage,
        format!("nostr:{} あたためる", mpk.to_bech32().unwrap()),
    )
    .tag(Tag::custom("e", [room2.as_str(), "", "root"]))
    .tag(Tag::public_key(mpk))
    .custom_created_at(Timestamp::from_secs(wall_now() - 20 * 60))
    .finalize(&namer)
    .unwrap();
    let late = publish(c, late).await;
    let r = h.reply_to(&mpk, &late).await;
    assert!(r.content.contains("遅すぎ"), "{}", r.content);

    // The log alone rebuilds the same world.
    let (path, live_ids, stopped) = {
        let b = h.bot.lock().unwrap();
        (
            b.config.db_path(),
            b.world.monsters.keys().cloned().collect::<Vec<_>>(),
            b.world.stopped.clone(),
        )
    };
    let replay = World::replay(&Db::open(&path).unwrap().entries().unwrap());
    assert_eq!(
        replay.monsters.keys().cloned().collect::<Vec<_>>(),
        live_ids
    );
    assert_eq!(replay.stopped, stopped);
    assert!(replay.stopped.contains(&room));
    h.stop();
}
