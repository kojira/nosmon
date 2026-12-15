//! E2E: neglect → lonely warnings → runaway (to the lab) → three people
//! from home say "おむかえ" there → back home.

mod common;

use nosmon_core::clock::{HOUR, MINUTE};
use nosmon_core::monster::Location;
use nostr_sdk::prelude::*;

use common::harness::{create_room, old_user, say, tell, Harness};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn neglect_runaway_and_pickup() {
    let h = Harness::start().await;
    let c = &h.client;
    let (alice, bob, carol) = (old_user(c).await, old_user(c).await, old_user(c).await);
    let room = create_room(c, &alice, "room-b").await;
    for i in 0..3 {
        say(c, &alice, &room, &format!("やあ {i}")).await;
    }
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let ask = tell(c, &alice, &room, &h.doctor, "たねまき").await;
    h.reply_to(&h.doctor, &ask).await;
    let ask = tell(c, &bob, &room, &h.doctor, "なづけ ミケ").await;
    h.reply_to(&h.doctor, &ask).await;
    h.advance(6 * HOUR + MINUTE).await;
    h.wait_for("draw", |e| e.content.contains("H = ")).await;
    say(c, &carol, &room, "きまるかな").await;
    h.wait_for("born", |e| e.content.contains("たまごが生まれた"))
        .await;
    let id = h.monster_id();
    let mpk = h.monster_pk(&id);

    // Neglect (people still chat so the room is not dormant).
    for step in 0..14 {
        h.advance(6 * HOUR).await;
        say(c, &bob, &room, &format!("ひま {step}")).await;
    }
    h.wait_for("lonely", |e| e.content.contains("さみしそう"))
        .await;
    for step in 0..6 {
        h.advance(6 * HOUR).await;
        say(c, &bob, &room, &format!("まだひま {step}")).await;
    }
    let home_post = h
        .wait_for("runaway", |e| {
            e.pubkey == mpk && e.content.contains("家出してしまった")
        })
        .await;
    assert!(home_post.content.contains("nostr:nevent1"));
    let loc = h.bot.lock().unwrap().world.monsters[&id]
        .monster
        .location
        .clone();
    let Location::Visiting { room: away, .. } = loc else {
        panic!("expected visiting, got {loc:?}");
    };
    assert_eq!(away, h.lab, "no other monster rooms: the lab takes it");
    let st = h
        .wait_for("visiting state", |e| {
            e.kind == Kind::Custom(30831)
                && e.pubkey == mpk
                && e.tags
                    .iter()
                    .any(|t| t.as_slice().get(3).map(String::as_str) == Some("visiting"))
        })
        .await;
    assert!(st.content.contains(&h.lab));

    // Care in the home room is refused: it is not there.
    let ask = tell(c, &alice, &room, &mpk, "ごはん").await;
    let r = h.reply_to(&mpk, &ask).await;
    assert!(r.content.contains("いない"), "{}", r.content);

    // Three home speakers say おむかえ at the lab.
    for who in [&alice, &bob] {
        let ask = tell(c, who, &h.lab, &mpk, "おむかえ").await;
        let r = h.reply_to(&mpk, &ask).await;
        assert!(r.content.contains("おむかえ"), "{}", r.content);
    }
    tell(c, &carol, &h.lab, &mpk, "おむかえ").await;
    h.wait_for("returned", |e| {
        e.pubkey == mpk && e.content.contains("おうちに帰ってきた")
    })
    .await;
    let m = h.bot.lock().unwrap().world.monsters[&id].monster.clone();
    assert_eq!(m.location, Location::Home);
    // Reset to 50 on return; the fast clock may already have decayed it a bit.
    assert!((49.0..=50.0).contains(&m.status.mood), "{}", m.status.mood);
    h.stop();
}
