#![allow(dead_code)]

use nosmon_art::Genome;
use nosmon_core::care::{care, CareOutcome, CareRequest, Refusal};
use nosmon_core::clock::{FakeClock, HOUR};
use nosmon_core::monster::{CareKind, Monster};
use nosmon_core::room::Room;
use nosmon_core::tick::{tick, TickContext, TickEvent};

pub const T0: u64 = 1_800_000_000;
pub const HOME: &str = "home-room";
pub const LAB: &str = "lab-room";

pub fn egg(clock: &FakeClock) -> Monster {
    Monster::new_egg("mon-1", "ぽち", Genome::from_seed(7), HOME, clock.now)
}

/// A room with `speakers` people having said 4+ messages just now.
pub fn lively_room(now: u64, speakers: usize) -> Room {
    let mut r = Room::new(HOME);
    for i in 0..4.max(speakers) {
        r.record(&format!("p{}", i % speakers), now - 60);
    }
    r
}

pub fn everyone(_: &str) -> bool {
    true
}

pub fn do_care(
    m: &mut Monster,
    who: &str,
    kind: CareKind,
    food: Option<&str>,
    now: u64,
    speakers: usize,
) -> Result<CareOutcome, Refusal> {
    let room = lively_room(now, speakers);
    let req = CareRequest {
        pubkey: who,
        kind,
        food,
        play: None,
        roll: 0,
        sent_at: now,
        now,
    };
    care(m, &room, &req, &everyone)
}

/// Ticks hour by hour for `hours`, collecting events.
pub fn run_hours(m: &mut Monster, clock: &mut FakeClock, hours: u64) -> Vec<TickEvent> {
    let mut all = Vec::new();
    for _ in 0..hours {
        clock.advance(HOUR);
        let ctx = TickContext {
            now: clock.now,
            dormant: false,
            lab_room: LAB,
        };
        all.extend(tick(m, &ctx));
    }
    all
}
