//! Bot downtime and dormancy shift every absolute timer: right after a long
//! stop no runaway, lab transfer or cooldown fires early.

mod common;

use common::*;
use nosmon_core::clock::{FakeClock, DAY, HOUR};
use nosmon_core::monster::{CareKind, Location, Monster};
use nosmon_core::runaway::run_away;
use nosmon_core::tick::{tick, TickContext, TickEvent};

fn step(m: &mut Monster, now: u64, dormant: bool) -> Vec<TickEvent> {
    tick(
        m,
        &TickContext {
            now,
            dormant,
            lab_room: LAB,
        },
    )
}

/// Hatched and neglected until the first lonely warning.
fn lonely(clock: &mut FakeClock) -> Monster {
    let mut m = egg(clock);
    run_hours(&mut m, clock, 48);
    let mut ev = Vec::new();
    while !ev.contains(&TickEvent::LonelyWarning { nth: 1 }) {
        ev = run_hours(&mut m, clock, 1);
    }
    m
}

#[test]
fn downtime_does_not_trigger_runaway() {
    let mut clock = FakeClock::new(T0);
    let mut m = lonely(&mut clock);
    let since = m.runaway.lonely_since.unwrap();
    clock.advance(30 * DAY);
    m.resume(clock.now);
    assert_eq!(m.runaway.lonely_since, Some(since + 30 * DAY));
    let ev = step(&mut m, clock.now + HOUR, false);
    assert!(!ev.contains(&TickEvent::RunawayDue), "{ev:?}");
    assert!(!m.is_away());
}

#[test]
fn downtime_and_dormancy_do_not_move_to_lab() {
    let mut clock = FakeClock::new(T0);
    let mut m = lonely(&mut clock);
    run_away(&mut m, "busy", clock.now);
    run_hours(&mut m, &mut clock, 13 * 24);
    clock.advance(20 * DAY);
    m.resume(clock.now);
    let ev = run_hours(&mut m, &mut clock, 2);
    assert!(!ev.contains(&TickEvent::TakenToLab), "{ev:?}");
    // Dormant days are not counted either.
    clock.advance(10 * DAY);
    step(&mut m, clock.now, true);
    assert!(matches!(m.location, Location::Visiting { .. }));
    let ev = run_hours(&mut m, &mut clock, 22);
    assert!(ev.contains(&TickEvent::TakenToLab), "{ev:?}");
}

#[test]
fn downtime_keeps_care_cooldowns_and_neglect() {
    let mut clock = FakeClock::new(T0);
    let mut m = egg(&clock);
    for _ in 0..3 {
        do_care(&mut m, "a", CareKind::Warm, None, clock.now, 2).unwrap();
    }
    let last = m.times.last_care_at.unwrap();
    clock.advance(5 * DAY);
    m.resume(clock.now);
    assert_eq!(m.times.last_care_at, Some(last + 5 * DAY));
    assert_eq!(m.care_limits.last_room_care, Some(last + 5 * DAY));
    assert_eq!(m.care_limits.window, (last + 5 * DAY, 3));
    assert!(do_care(&mut m, "b", CareKind::Warm, None, clock.now, 2).is_err());
}
