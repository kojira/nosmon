//! Loneliness warnings, running away, staying elsewhere and coming home.

use crate::clock::{Timestamp, DAY, HOUR};
use crate::monster::{Location, Monster};
use crate::tick::TickEvent;

pub const LONELY_BELOW: f32 = 20.0;
pub const SECOND_WARNING_AFTER: u64 = 12 * HOUR;
pub const RUNAWAY_AFTER: u64 = 24 * HOUR;
pub const CONTENT_AT: f32 = 60.0;
pub const NATURAL_RETURN_AFTER: u64 = 12 * HOUR;
pub const PICKUP_WINDOW: u64 = 24 * HOUR;
pub const PICKUPS_NEEDED: usize = 3;
pub const SEND_HOMES_NEEDED: usize = 2;
/// Speakers of another room needed to adopt a monster from the lab.
pub const ADOPTIONS_NEEDED: usize = 3;
pub const LAB_AFTER: u64 = 14 * DAY;
/// Speakers count for pickup / sendhome when they spoke within this.
pub const RECENT_SPEAKER: u64 = 7 * DAY;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnReason {
    /// a. three people from home said おむかえ.
    Pickup,
    /// b. mood and bond ≥ 60 for 12h while visiting.
    Natural,
    /// c. two residents said おかえり.
    SentHome,
}

/// A room the monster could run to, as seen by the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destination {
    pub room: String,
    /// Has a resident monster (other than this one).
    pub has_monster: bool,
    pub dormant: bool,
    /// Adult or illegal as flagged by curators.
    pub flagged: bool,
    /// Its own monster is away (waiting for a return).
    pub waiting: bool,
    pub cares_last_24h: u32,
}

/// Picks the busiest eligible room, or the lab when none qualifies.
pub fn choose_destination(home: &str, candidates: &[Destination], lab_room: &str) -> String {
    candidates
        .iter()
        .filter(|d| d.room != home && d.has_monster && !d.dormant && !d.flagged && !d.waiting)
        .max_by(|a, b| {
            a.cares_last_24h
                .cmp(&b.cares_last_24h)
                .then_with(|| b.room.cmp(&a.room))
        })
        .map_or_else(|| lab_room.to_owned(), |d| d.room.clone())
}

fn lonely(m: &Monster) -> bool {
    m.status.mood < LONELY_BELOW && m.status.bond < LONELY_BELOW
}

fn content(m: &Monster) -> bool {
    m.status.mood >= CONTENT_AT && m.status.bond >= CONTENT_AT
}

/// Per-step timers, called from `tick` (not during dormancy).
pub(crate) fn step(m: &mut Monster, lab_room: &str, now: Timestamp, ev: &mut Vec<TickEvent>) {
    match m.location.clone() {
        Location::Home => home_step(m, now, ev),
        Location::Visiting { since, .. } => {
            if now >= since + LAB_AFTER {
                m.location = Location::Lab {
                    room: lab_room.to_owned(),
                    since: now,
                };
                m.runaway.content_since = None;
                ev.push(TickEvent::TakenToLab);
                return;
            }
            if content(m) {
                let start = *m.runaway.content_since.get_or_insert(now);
                if now >= start + NATURAL_RETURN_AFTER {
                    come_home(m, ReturnReason::Natural, ev);
                }
            } else {
                m.runaway.content_since = None;
            }
        }
        Location::Lab { .. } => {}
    }
}

fn home_step(m: &mut Monster, now: Timestamp, ev: &mut Vec<TickEvent>) {
    if !lonely(m) {
        m.runaway.lonely_since = None;
        m.runaway.warnings_sent = 0;
        return;
    }
    let start = *m.runaway.lonely_since.get_or_insert(now);
    let r = &mut m.runaway;
    if r.warnings_sent == 0 {
        r.warnings_sent = 1;
        ev.push(TickEvent::LonelyWarning { nth: 1 });
    } else if r.warnings_sent == 1 && now >= start + SECOND_WARNING_AFTER {
        r.warnings_sent = 2;
        ev.push(TickEvent::LonelyWarning { nth: 2 });
    } else if r.warnings_sent == 2 && now >= start + RUNAWAY_AFTER {
        r.warnings_sent = 3;
        ev.push(TickEvent::RunawayDue);
    }
}

/// Moves the monster to `room` (from [`choose_destination`]).
pub fn run_away(m: &mut Monster, room: &str, now: Timestamp) {
    m.location = Location::Visiting {
        room: room.to_owned(),
        since: now,
    };
    m.runaway = Default::default();
    m.care_limits = Default::default();
}

fn come_home(m: &mut Monster, reason: ReturnReason, ev: &mut Vec<TickEvent>) {
    m.location = Location::Home;
    m.status.mood = 50.0;
    m.status.bond = (m.status.bond + 10.0).min(100.0);
    m.runaway = Default::default();
    m.care_limits = Default::default();
    ev.push(TickEvent::ReturnedHome { reason });
}

/// "おむかえ" said in the room the monster is in. `home_speaker` tells
/// whether the person spoke in the home room within 7 days. At the lab a
/// single home speaker takes it back at once; other rooms use
/// [`adopt_from_lab`].
pub fn pickup(m: &mut Monster, pubkey: &str, home_speaker: bool, now: Timestamp) -> Vec<TickEvent> {
    let mut ev = Vec::new();
    match m.location {
        Location::Lab { .. } if home_speaker => come_home(m, ReturnReason::Pickup, &mut ev),
        Location::Visiting { .. } if home_speaker => {
            let p = &mut m.runaway.pickups;
            p.retain(|_, t| now < *t + PICKUP_WINDOW);
            p.insert(pubkey.to_owned(), now);
            if p.len() >= PICKUPS_NEEDED {
                come_home(m, ReturnReason::Pickup, &mut ev);
            }
        }
        _ => {}
    }
    ev
}

/// "おかえり" from a resident of the visiting room (spoke there within 7 days).
pub fn send_home(m: &mut Monster, pubkey: &str, resident: bool) -> Vec<TickEvent> {
    let mut ev = Vec::new();
    if resident && matches!(m.location, Location::Visiting { .. }) {
        m.runaway.send_homes.insert(pubkey.to_owned());
        if m.runaway.send_homes.len() >= SEND_HOMES_NEEDED {
            come_home(m, ReturnReason::SentHome, &mut ev);
        }
    }
    ev
}

/// "おむかえ" for a monster at the lab from a speaker of another empty
/// room `room`. The third distinct speaker within 24 hours makes `room` its
/// new home. Returns true when the monster moved.
pub fn adopt_vote(m: &mut Monster, room: &str, pubkey: &str, now: Timestamp) -> bool {
    if !matches!(m.location, Location::Lab { .. }) || room == m.home {
        return false;
    }
    let votes = m.runaway.adoptions.entry(room.to_owned()).or_default();
    votes.retain(|_, t| now < *t + PICKUP_WINDOW);
    votes.insert(pubkey.to_owned(), now);
    if votes.len() < ADOPTIONS_NEEDED {
        return false;
    }
    adopt_from_lab(m, room)
}

/// Lab pickup by another room: the monster moves in there for good.
pub fn adopt_from_lab(m: &mut Monster, new_home: &str) -> bool {
    if !matches!(m.location, Location::Lab { .. }) {
        return false;
    }
    m.home = new_home.to_owned();
    m.location = Location::Home;
    m.runaway = Default::default();
    m.care_limits = Default::default();
    true
}
