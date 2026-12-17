mod common;

use common::*;
use nosmon_art::{Build, Lineage, Stage};
use nosmon_core::clock::{FakeClock, DAY, HOUR};
use nosmon_core::monster::{Branch, CareKind};
use nosmon_core::tick::{tick, TickContext, TickEvent};

#[test]
fn egg_to_venerable_elder_with_fake_clock() {
    let mut clock = FakeClock::new(T0);
    let mut m = egg(&clock);
    for who in ["a", "b", "c"] {
        clock.advance(31 * 60);
        do_care(&mut m, who, CareKind::Warm, None, clock.now, 3).unwrap();
    }
    assert_eq!(m.warm_count, 3);
    let ev = run_hours(&mut m, &mut clock, 43);
    assert!(
        ev.contains(&TickEvent::Hatched {
            branch: Branch::Lively
        }),
        "{ev:?}"
    );
    assert_eq!(m.stage, Stage::Larva);

    // Feed-heavy larva → sturdy adult. Eating and play dirty it, so it is
    // cared for hourly with a bath in every round to stay well.
    let plan = [
        CareKind::Feed,
        CareKind::Bath,
        CareKind::Feed,
        CareKind::Toilet,
        CareKind::Feed,
        CareKind::Play,
    ];
    for i in 0..(5 * 24 - 1) {
        let who = format!("p{}", i % 3);
        let kind = plan[i % plan.len()];
        do_care(&mut m, &who, kind, Some("やさい"), clock.now, 2).unwrap();
        run_hours(&mut m, &mut clock, 1);
    }
    let ev = run_hours(&mut m, &mut clock, 12);
    assert_eq!(m.stage, Stage::Adult, "{ev:?}");
    assert_eq!(m.lineage, Lineage::Standard);
    assert_eq!(m.build, Some(Build::Sturdy), "{:?}", m.stage_log);

    run_hours(&mut m, &mut clock, 14 * 24);
    assert_eq!(m.stage, Stage::Elder);
    assert!(m.title.is_some());
    let ev = run_hours(&mut m, &mut clock, 7 * 24);
    assert!(ev.contains(&TickEvent::Venerable));
    assert!(m.venerable);
    run_hours(&mut m, &mut clock, 30 * 24);
    assert_eq!(m.stage, Stage::Elder);
}

#[test]
fn warming_shortens_incubation_but_not_below_24h() {
    let mut clock = FakeClock::new(T0);
    let mut m = egg(&clock);
    run_hours(&mut m, &mut clock, 47);
    assert_eq!(m.stage, Stage::Egg);
    run_hours(&mut m, &mut clock, 1);
    assert_eq!(m.stage, Stage::Larva);
    assert_eq!(m.branch, Some(Branch::Mellow));
    assert_eq!(nosmon_core::tick::egg_time(100, 1), 24 * HOUR);
}

#[test]
fn more_warmers_hatch_sooner() {
    use nosmon_core::tick::egg_time;
    assert_eq!(egg_time(0, 0), 48 * HOUR);
    assert_eq!(egg_time(6, 1), 36 * HOUR);
    assert_eq!(egg_time(100, 1), 24 * HOUR);
    assert_eq!(egg_time(100, 2), 12 * HOUR);
    assert_eq!(egg_time(100, 3), 8 * HOUR);
    assert_eq!(egg_time(6, 2), 18 * HOUR);
    assert_eq!(egg_time(5, 5), 38 * HOUR / 5);
    assert_eq!(egg_time(100, 10), 24 * HOUR / 10);
    assert_eq!(egg_time(100, 50), 24 * HOUR / 10);
}

#[test]
fn bot_downtime_and_dormancy_are_not_counted() {
    let mut clock = FakeClock::new(T0);
    let mut m = egg(&clock);
    run_hours(&mut m, &mut clock, 10);
    let warmth = m.status.warmth;
    clock.advance(30 * DAY);
    m.resume(clock.now);
    tick(
        &mut m,
        &TickContext {
            now: clock.now,
            dormant: false,
            lab_room: LAB,
        },
    );
    assert_eq!(m.status.warmth, warmth);
    clock.advance(5 * DAY);
    tick(
        &mut m,
        &TickContext {
            now: clock.now,
            dormant: true,
            lab_room: LAB,
        },
    );
    assert_eq!(m.stage, Stage::Egg);
    assert_eq!(m.times.stage_elapsed, 10 * HOUR);
}

#[test]
fn hourly_decay_follows_table() {
    let mut clock = FakeClock::new(T0);
    let mut m = egg(&clock);
    run_hours(&mut m, &mut clock, 48);
    let before = m.status;
    run_hours(&mut m, &mut clock, 1);
    assert!((before.hunger - m.status.hunger - 4.0).abs() < 0.01);
    assert!((m.status.toilet - before.toilet - 5.0).abs() < 0.01);
}
