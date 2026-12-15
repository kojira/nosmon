mod common;

use common::*;
use nosmon_core::clock::{FakeClock, DAY, HOUR};
use nosmon_core::monster::{Location, Monster};
use nosmon_core::runaway::{
    adopt_from_lab, choose_destination, pickup, run_away, send_home, Destination, ReturnReason,
};
use nosmon_core::tick::TickEvent;

/// Hatches the egg, then neglects it until a runaway is due; moves it away.
fn neglected(clock: &mut FakeClock) -> Monster {
    let mut m = egg(clock);
    run_hours(&mut m, clock, 48);
    let ev = run_hours(&mut m, clock, 60);
    let warnings: Vec<_> = ev
        .iter()
        .filter(|e| matches!(e, TickEvent::LonelyWarning { .. }))
        .collect();
    assert_eq!(warnings.len(), 2, "{ev:?}");
    assert!(ev.contains(&TickEvent::RunawayDue), "{ev:?}");
    let dest = choose_destination(HOME, &rooms(), LAB);
    assert_eq!(dest, "busy");
    run_away(&mut m, &dest, clock.now);
    m
}

fn rooms() -> Vec<Destination> {
    let d = |room: &str, cares, has_monster, dormant, flagged, waiting| Destination {
        room: room.into(),
        has_monster,
        dormant,
        flagged,
        waiting,
        cares_last_24h: cares,
    };
    vec![
        d("quiet", 2, true, false, false, false),
        d("busy", 9, true, false, false, false),
        d("sleepy", 50, true, true, false, false),
        d("nsfw", 50, true, false, true, false),
        d("empty", 50, false, false, false, false),
        d("away", 50, true, false, false, true),
    ]
}

#[test]
fn no_eligible_room_goes_to_lab() {
    let only_bad = &rooms()[2..];
    assert_eq!(choose_destination(HOME, only_bad, LAB), LAB);
}

#[test]
fn pickup_by_three_home_speakers() {
    let mut clock = FakeClock::new(T0);
    let mut m = neglected(&mut clock);
    assert!(m.blocks_seeding_in(HOME));
    assert!(pickup(&mut m, "a", true, clock.now).is_empty());
    assert!(pickup(&mut m, "x", false, clock.now).is_empty());
    assert!(pickup(&mut m, "b", true, clock.now).is_empty());
    let ev = pickup(&mut m, "c", true, clock.now + HOUR);
    assert_eq!(
        ev,
        vec![TickEvent::ReturnedHome {
            reason: ReturnReason::Pickup
        }]
    );
    assert_eq!(m.location, Location::Home);
    assert_eq!(m.status.mood, 50.0);
}

#[test]
fn pickups_older_than_24h_expire() {
    let mut clock = FakeClock::new(T0);
    let mut m = neglected(&mut clock);
    pickup(&mut m, "a", true, clock.now);
    pickup(&mut m, "b", true, clock.now);
    assert!(pickup(&mut m, "c", true, clock.now + 25 * HOUR).is_empty());
    assert!(m.is_away());
}

#[test]
fn natural_return_after_12h_content() {
    let mut clock = FakeClock::new(T0);
    let mut m = neglected(&mut clock);
    let stage_elapsed = m.times.stage_elapsed;
    m.status.mood = 100.0;
    m.status.bond = 100.0;
    m.status.hunger = 100.0;
    m.status.clean = 100.0;
    let ev = run_hours(&mut m, &mut clock, 13);
    assert!(
        ev.contains(&TickEvent::ReturnedHome {
            reason: ReturnReason::Natural
        }),
        "{ev:?}"
    );
    assert_eq!(m.location, Location::Home);
    assert!(
        m.times.stage_elapsed - stage_elapsed < 2 * HOUR,
        "stage time paused while away"
    );
}

#[test]
fn send_home_by_two_residents() {
    let mut clock = FakeClock::new(T0);
    let mut m = neglected(&mut clock);
    assert!(send_home(&mut m, "r1", true).is_empty());
    assert!(send_home(&mut m, "r1", true).is_empty());
    assert!(send_home(&mut m, "x", false).is_empty());
    let ev = send_home(&mut m, "r2", true);
    assert_eq!(
        ev,
        vec![TickEvent::ReturnedHome {
            reason: ReturnReason::SentHome
        }]
    );
}

#[test]
fn lab_after_14_days_then_pickup_or_adoption() {
    let mut clock = FakeClock::new(T0);
    let mut m = neglected(&mut clock);
    let ev = run_hours(&mut m, &mut clock, 14 * 24);
    assert!(ev.contains(&TickEvent::TakenToLab));
    assert!(matches!(m.location, Location::Lab { .. }));
    assert!(!m.blocks_seeding_in(HOME));
    let mut other = m.clone();
    clock.advance(DAY);
    let ev = pickup(&mut m, "a", true, clock.now);
    assert_eq!(
        ev,
        vec![TickEvent::ReturnedHome {
            reason: ReturnReason::Pickup
        }]
    );
    assert!(adopt_from_lab(&mut other, "new-room"));
    assert_eq!(other.home, "new-room");
    assert_eq!(other.location, Location::Home);
}

#[test]
fn adoption_needs_three_speakers_of_one_room() {
    use nosmon_core::runaway::adopt_vote;
    let mut clock = FakeClock::new(T0);
    let mut m = neglected(&mut clock);
    assert!(
        !adopt_vote(&mut m, "other", "a", clock.now),
        "not at the lab"
    );
    run_hours(&mut m, &mut clock, 14 * 24);
    assert!(matches!(m.location, Location::Lab { .. }));
    assert!(
        !adopt_vote(&mut m, HOME, "a", clock.now),
        "home uses pickup"
    );
    assert!(!adopt_vote(&mut m, "other", "a", clock.now));
    assert!(
        !adopt_vote(&mut m, "other", "a", clock.now),
        "same person twice"
    );
    assert!(
        !adopt_vote(&mut m, "third", "b", clock.now),
        "votes are per room"
    );
    assert!(!adopt_vote(&mut m, "other", "b", clock.now));
    assert!(adopt_vote(&mut m, "other", "c", clock.now + HOUR));
    assert_eq!(m.home, "other");
    assert_eq!(m.location, Location::Home);
    assert!(m.runaway.adoptions.is_empty());
}
