//! "Spoke in this room recently" is never met by the command message
//! itself: lab pickup, adoption, pickup and sendhome.

mod common;

use common::kit::Kit;
use nosmon_core::monster::Location;

fn place(k: &mut Kit, id: &str, location: Location) {
    k.bot.world.monsters.get_mut(id).unwrap().monster.location = location;
}

fn location(k: &Kit, id: &str) -> Location {
    k.bot.world.monsters[id].monster.location.clone()
}

#[test]
fn a_command_alone_does_not_bring_a_lab_monster_home_or_count_for_adoption() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let home = k.room(&owner);
    let id = k.hatch(&home, "ミケ");
    let mpk = k.monster_pk(&id);
    let lab = k.lab.clone();
    let since = k.now();
    place(&mut k, &id, Location::Lab { room: lab, since });

    // An old account that never spoke in the old home.
    let silent = k.old_user();
    let r = k.tell(&silent, &home, &mpk, "おむかえ");
    assert!(r[0].contains("直近7日に話した人"), "{r:?}");
    assert!(matches!(location(&k, &id), Location::Lab { .. }));

    // Old accounts that never spoke in another room: no adoption votes.
    let other = k.room(&owner);
    for _ in 0..3 {
        let p = k.old_user();
        let r = k.tell(&p, &other, &mpk, "おむかえ");
        assert!(r[0].contains("直近7日に話した人"), "{r:?}");
    }
    assert!(matches!(location(&k, &id), Location::Lab { .. }));
    assert!(k.bot.world.monsters[&id]
        .monster
        .runaway
        .adoptions
        .is_empty());
}

#[test]
fn a_command_alone_does_not_count_for_pickup_or_sendhome() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let (home, visited) = (k.room(&owner), k.room(&owner));
    let id = k.hatch(&home, "ミケ");
    let mpk = k.monster_pk(&id);
    let since = k.now();
    place(
        &mut k,
        &id,
        Location::Visiting {
            room: visited.clone(),
            since,
        },
    );

    // Two old accounts that never spoke in the old home or the visited room.
    let (a, silent) = (k.old_user(), k.old_user());
    let r = k.tell(&a, &visited, &mpk, "おむかえ");
    assert!(r[0].contains("元の部屋で直近7日"), "{r:?}");
    let r = k.tell(&silent, &visited, &mpk, "おかえり");
    assert!(r[0].contains("おかえりを言えるのは"), "{r:?}");
    let m = &k.bot.world.monsters[&id].monster;
    assert!(m.runaway.pickups.is_empty() && m.runaway.send_homes.is_empty());
    assert!(matches!(location(&k, &id), Location::Visiting { .. }));

    // Having spoken in the visited room before, sendhome counts.
    k.say(&silent, &visited, "こんにちは");
    let r = k.tell(&silent, &visited, &mpk, "おかえり");
    assert!(r[0].contains("1人"), "{r:?}");
}
