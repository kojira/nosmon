mod common;

use common::*;
use nosmon_art::Stage;
use nosmon_core::care::{care, CareRequest, Refusal};
use nosmon_core::clock::{FakeClock, MINUTE};
use nosmon_core::monster::{CareKind, Monster};
use nosmon_core::room::Room;
use nosmon_core::text::{refusal_text, Lang};

fn larva(clock: &mut FakeClock) -> Monster {
    let mut m = egg(clock);
    run_hours(&mut m, clock, 48);
    assert_eq!(m.stage, Stage::Larva);
    m
}

#[test]
fn wrong_stage() {
    let mut clock = FakeClock::new(T0);
    let mut m = egg(&clock);
    let r = do_care(&mut m, "a", CareKind::Feed, None, clock.now, 2).unwrap_err();
    assert_eq!(r, Refusal::WrongStage { stage: Stage::Egg });
    assert!(refusal_text(Lang::Ja, "ぽち", &r).contains("たまご"));
    let mut m = larva(&mut clock);
    let r = do_care(&mut m, "a", CareKind::Warm, None, clock.now, 2).unwrap_err();
    assert!(matches!(
        r,
        Refusal::WrongStage {
            stage: Stage::Larva
        }
    ));
}

#[test]
fn room_and_person_cooldowns() {
    let mut clock = FakeClock::new(T0);
    let mut m = larva(&mut clock);
    do_care(&mut m, "a", CareKind::Feed, None, clock.now, 2).unwrap();
    let now = clock.advance(5 * MINUTE);
    let r = do_care(&mut m, "b", CareKind::Play, None, now, 2).unwrap_err();
    assert_eq!(
        r,
        Refusal::RoomCooldown {
            remaining: 5 * MINUTE
        }
    );
    assert!(refusal_text(Lang::Ja, "ぽち", &r).contains("あと 5分"));
    // The per-person wait is no longer than the room's: once the room may
    // be cared for again, the same person may do it.
    let now = clock.advance(5 * MINUTE);
    do_care(&mut m, "a", CareKind::Play, None, now, 2).unwrap();
    let now = clock.advance(10 * MINUTE);
    do_care(&mut m, "b", CareKind::Play, None, now, 2).unwrap();
}

#[test]
fn snack_limit_per_day() {
    let mut clock = FakeClock::new(T0);
    let mut m = larva(&mut clock);
    for who in ["a", "b", "c"] {
        clock.advance(11 * MINUTE);
        do_care(&mut m, who, CareKind::Snack, None, clock.now, 2).unwrap();
    }
    clock.advance(11 * MINUTE);
    let r = do_care(&mut m, "d", CareKind::Snack, None, clock.now, 2).unwrap_err();
    assert_eq!(r, Refusal::SnackLimit);
}

#[test]
fn not_lively_and_caller_filter() {
    let mut clock = FakeClock::new(T0);
    let m = larva(&mut clock);
    let now = clock.now;
    let mut room = Room::new(HOME);
    for _ in 0..5 {
        room.record("solo", now - 60);
    }
    let req = CareRequest {
        pubkey: "solo",
        kind: CareKind::Feed,
        food: None,
        sent_at: now,
        now,
    };
    let r = care(&mut m.clone(), &room, &req, &everyone).unwrap_err();
    assert_eq!(
        r,
        Refusal::NotLively {
            speakers: 1,
            messages: 5
        }
    );
    assert!(refusal_text(Lang::Ja, "ぽち", &r).contains("いま1人で"));
    room.record("newbie", now - 30);
    let r = care(&mut m.clone(), &room, &req, &|p: &str| p != "newbie").unwrap_err();
    assert!(matches!(r, Refusal::NotLively { speakers: 1, .. }));
    assert!(care(&mut m.clone(), &room, &req, &everyone).is_ok());
    let stale = CareRequest {
        now: now + 31 * MINUTE,
        sent_at: now + 31 * MINUTE,
        ..req
    };
    assert!(matches!(
        care(&mut m.clone(), &room, &stale, &everyone),
        Err(Refusal::NotLively { .. })
    ));
}

#[test]
fn late_delivery_is_refused() {
    let mut clock = FakeClock::new(T0);
    let mut m = larva(&mut clock);
    let room = lively_room(clock.now, 2);
    let req = CareRequest {
        pubkey: "a",
        kind: CareKind::Feed,
        food: None,
        sent_at: clock.now - 11 * MINUTE,
        now: clock.now,
    };
    assert_eq!(
        care(&mut m, &room, &req, &everyone).unwrap_err(),
        Refusal::TooLate
    );
}

#[test]
fn warming_alone_in_a_quiet_room() {
    let clock = FakeClock::new(T0);
    let m = egg(&clock);
    let now = clock.now;
    let room = Room::new("r");
    let everyone = |_: &str| true;
    let req = CareRequest {
        pubkey: "solo",
        kind: CareKind::Warm,
        food: None,
        sent_at: now,
        now,
    };
    assert!(care(&mut m.clone(), &room, &req, &everyone).is_ok());
}
