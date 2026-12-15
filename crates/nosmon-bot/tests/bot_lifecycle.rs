//! Restart: the rebuilt world equals the live one, and downtime fires no
//! runaway, lab transfer or naming deadline.

mod common;

use nosmon_bot::entry::Entry;
use nosmon_bot::world::World;
use nosmon_core::clock::{DAY, HOUR, MINUTE};
use nosmon_core::monster::Location;
use nosmon_core::runaway::{LAB_AFTER, RUNAWAY_AFTER};

use common::kit::Kit;

#[test]
fn rebuilt_state_matches_live_state() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let mpk = k.monster_pk(&id);
    let (a, b) = (k.old_user(), k.old_user());
    for (i, who) in [&a, &b, &a, &b].into_iter().enumerate() {
        k.say(who, &room, &format!("雨の海 {i}"));
    }
    k.advance(40 * MINUTE);
    for (i, who) in [&a, &b, &a, &b].into_iter().enumerate() {
        k.say(who, &room, &format!("雨がふる海 {i}"));
    }
    k.tell(&a, &room, &mpk, "あたためる");
    k.advance(25 * MINUTE);
    let live = k.bot.world.monsters[&id].monster.clone();
    assert_eq!(live.warm_count, 1);
    let points: f32 = nosmon_art::Element::ALL
        .iter()
        .map(|&e| live.types.get(e))
        .sum();
    assert!(points > 0.0, "topic points were applied");
    k.bot.shutdown().unwrap();
    let entries = k.bot.db.entries().unwrap();
    assert!(matches!(entries.last(), Some(Entry::Shutdown { .. })));
    let kinds = |f: fn(&Entry) -> bool| entries.iter().filter(|e| f(e)).count();
    assert!(kinds(|e| matches!(e, Entry::Care { .. })) >= 1);
    assert!(kinds(|e| matches!(e, Entry::Topic { .. })) >= 1);
    let rebuilt = World::replay(&entries);
    assert_eq!(rebuilt.monsters[&id].monster, live);
    assert_eq!(rebuilt.dex, k.bot.world.dex);
    assert_eq!(rebuilt.care_times, k.bot.world.care_times);
}

#[test]
fn downtime_fires_no_runaway_lab_or_deadline() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let away_room = k.room(&owner);
    let id2 = k.hatch(&away_room, "タマ");
    let now = k.now();
    // Lonely for 20 hours: the runaway is 4 hours away.
    let m = &mut k.bot.world.monsters.get_mut(&id).unwrap().monster;
    m.runaway.lonely_since = Some(now - 20 * HOUR);
    m.runaway.warnings_sent = 2;
    (m.status.mood, m.status.bond) = (5.0, 5.0);
    // The second one has been visiting the first room for 13 days.
    let m2 = &mut k.bot.world.monsters.get_mut(&id2).unwrap().monster;
    m2.location = Location::Visiting {
        room: room.clone(),
        since: now - LAB_AFTER + DAY,
    };
    // A third room is in its naming window.
    let third = k.room(&owner);
    for i in 0..3 {
        k.say(&owner, &third, &format!("{i}"));
    }
    let doctor = k.bot.doctor.public_key();
    k.tell(&owner, &third, &doctor, "たねまき");
    let deadline = k.bot.world.seedings[&third].book.deadline;
    k.bot.shutdown().unwrap();

    // Down for 30 days.
    let stopped = k.now();
    k.reopen(stopped + 30 * DAY);
    let shift = 30 * DAY;
    assert_eq!(k.bot.world.seedings[&third].book.deadline, deadline + shift);
    k.advance(MINUTE);
    let m = &k.bot.world.monsters[&id].monster;
    assert_eq!(m.location, Location::Home, "no runaway right after restart");
    assert!(m.runaway.lonely_since.unwrap() + RUNAWAY_AFTER > k.now());
    let m2 = &k.bot.world.monsters[&id2].monster;
    assert!(
        matches!(m2.location, Location::Visiting { .. }),
        "{:?}",
        m2.location
    );
    assert!(
        k.bot.world.seedings[&third].draw.is_none(),
        "deadline not passed"
    );
    assert!(k.posts().iter().all(|e| !e.content.contains("家出")));
    // The remaining time still runs out normally once the room is awake
    // (after 30 silent days it is dormant, which also pauses the timers).
    k.say(&owner, &room, "ただいま");
    k.advance(5 * HOUR);
    let m = &k.bot.world.monsters[&id].monster;
    assert!(m.is_away(), "runs away once the real 24 hours are over");
}
