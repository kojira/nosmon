//! Lab pickup from the old home and from other rooms, one monster per
//! room, and running away into a room that already has a monster.

mod common;

use nosmon_bot::bot::Output;
use nosmon_core::clock::HOUR;
use nosmon_core::monster::Location;
use nostr_sdk::prelude::*;

use common::kit::Kit;

fn send_to_lab(k: &mut Kit, id: &str) {
    let lab = k.lab.clone();
    let now = k.now();
    let m = &mut k.bot.world.monsters.get_mut(id).unwrap().monster;
    m.location = Location::Lab {
        room: lab,
        since: now,
    };
}

fn location(k: &Kit, id: &str) -> (String, Location) {
    let m = &k.bot.world.monsters[id].monster;
    (m.home.clone(), m.location.clone())
}

#[test]
fn lab_pickup_from_the_old_home_by_one_speaker() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let home = k.room(&owner);
    let id = k.hatch(&home, "ミケ");
    let mpk = k.monster_pk(&id);
    send_to_lab(&mut k, &id);

    // Said in the lab itself: refused, it must come from a room.
    let bob = k.old_user();
    let lab = k.lab.clone();
    let r = k.tell(&bob, &lab, &mpk, "おむかえ");
    assert!(r[0].contains("自分たちの部屋"), "{r:?}");
    // Someone who has not spoken in the home room is refused.
    let fresh = Keys::generate();
    let r = k.tell(&fresh, &home, &mpk, "おむかえ");
    assert!(r[0].contains("話した人"), "{r:?}");
    assert!(matches!(location(&k, &id).1, Location::Lab { .. }));

    k.say(&bob, &home, "かえってきて");
    k.tell(&bob, &home, &mpk, "おむかえ");
    assert_eq!(location(&k, &id), (home.clone(), Location::Home));
    assert!(
        k.posts()
            .iter()
            .any(|e| e.pubkey == k.bot.doctor.public_key()
                && e.content.contains("おうちに帰ってきた"))
    );
}

#[test]
fn lab_pickup_never_puts_two_monsters_in_a_room() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let home = k.room(&owner);
    let id = k.hatch(&home, "ミケ");
    let mpk = k.monster_pk(&id);
    send_to_lab(&mut k, &id);
    // The released home gets a new monster.
    let other = k.hatch(&home, "タマ");
    assert_ne!(other, id);

    let bob = k.old_user();
    k.say(&bob, &home, "ミケかえってきて");
    let r = k.tell(&bob, &home, &mpk, "おむかえ");
    assert!(r[0].contains("ほかののすもん"), "{r:?}");
    assert!(matches!(location(&k, &id).1, Location::Lab { .. }));
    assert_eq!(k.bot.world.in_room(&home).len(), 1);

    // Another empty room adopts it with three speakers.
    let new_home = k.room(&owner);
    let people: Vec<Keys> = (0..3).map(|_| k.old_user()).collect();
    for (i, p) in people.iter().enumerate() {
        k.say(p, &new_home, "うちにおいで");
        let r = k.tell(p, &new_home, &mpk, "おむかえ");
        if i < 2 {
            assert!(r[0].contains(&format!("{}人／3人", i + 1)), "{r:?}");
            assert!(matches!(location(&k, &id).1, Location::Lab { .. }));
        }
    }
    assert_eq!(location(&k, &id), (new_home.clone(), Location::Home));
    assert!(k
        .posts()
        .iter()
        .any(|e| e.pubkey == k.bot.doctor.public_key() && e.content.contains("新しいおうち")));
    // The adopting room is now taken too: a later lab monster cannot come.
    for room in [&home, &new_home] {
        assert_eq!(k.bot.world.in_room(room).len(), 1, "{room}");
    }
}

#[test]
fn runaway_into_a_room_with_another_monster() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let (a, b) = (k.room(&owner), k.room(&owner));
    let ida = k.hatch(&a, "ミケ");
    let idb = k.hatch(&b, "タマ");
    let mpk = k.monster_pk(&ida);
    let chat = (k.old_user(), k.old_user());
    for step in 0..6 {
        let s = &mut k.bot.world.monsters.get_mut(&ida).unwrap().monster.status;
        (s.mood, s.bond) = (5.0, 5.0);
        k.bot.world.monsters.get_mut(&idb).unwrap().monster.status = Default::default();
        k.say(&chat.0, &a, &format!("ひま {step}"));
        k.say(&chat.1, &b, &format!("ひま {step}"));
        k.advance(6 * HOUR);
    }
    let (_, loc) = location(&k, &ida);
    let Location::Visiting { room, .. } = loc else {
        panic!("expected visiting, got {loc:?}");
    };
    assert_eq!(room, b, "the other monster's room, not the lab");
    let in_b: Vec<String> = k
        .posts()
        .iter()
        .filter(|e| e.tags.iter().any(|t| t.as_slice().get(1) == Some(&b)))
        .map(|e| e.content.clone())
        .collect();
    assert!(
        in_b.iter().any(|t| t.contains("家出してやってきた")),
        "{in_b:?}"
    );
    assert!(
        in_b.iter().any(|t| t.contains("並んですわっている")),
        "{in_b:?}"
    );
    assert!(k
        .posts()
        .iter()
        .any(|e| e.content.contains("家出してしまった") && e.content.contains("nevent1")));
    // State event: home e tag, visiting e tag, doctor p tag, t tag; also
    // sent to the room relay hints.
    let (state, extra) = k
        .out
        .iter()
        .rev()
        .find_map(|o| match o {
            Output::PublishAlso(e, extra) if e.pubkey == mpk => Some((e, extra)),
            _ => None,
        })
        .unwrap();
    let tags: Vec<Vec<String>> = state.tags.iter().map(|t| t.as_slice().to_vec()).collect();
    assert!(tags.contains(&vec!["e".into(), a.clone()]));
    assert!(tags.contains(&vec!["e".into(), b.clone(), "".into(), "visiting".into()]));
    assert!(tags.contains(&vec!["p".into(), k.bot.doctor.public_key().to_hex()]));
    assert!(tags.contains(&vec!["t".into(), "nosmon".into()]));
    assert!(
        extra.iter().any(|u| u.contains("hint.example")),
        "{extra:?}"
    );
}
