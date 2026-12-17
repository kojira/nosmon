//! Care commands: spacing and liveliness checks, then table effects.

use nosmon_art::{Element, Stage};

use crate::care_table::care_table;
use crate::clock::{local_day, local_hour, Timestamp, MINUTE};
use crate::food::lookup_food;
use crate::monster::{CareKind, Monster};
use crate::play::choose_play;
use crate::room::{Liveliness, Room, LIVELY_MIN_SPEAKERS};
use crate::stats::{StatKind, Stats, StatusView};
use crate::types::element_from_key;

pub const ROOM_INTERVAL: u64 = 10 * MINUTE;
pub const PERSON_INTERVAL: u64 = 10 * MINUTE;
pub const SNACKS_PER_DAY: u32 = 3;
/// Mentions delivered later than this are not treated as care.
pub const MAX_DELAY: u64 = 10 * MINUTE;

/// Why a care request was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Warm outside the egg stage, or other care during it.
    WrongStage {
        stage: Stage,
    },
    RoomCooldown {
        remaining: u64,
    },
    PersonCooldown {
        remaining: u64,
    },
    SnackLimit,
    TooLate,
}

/// Everything that changed, for the reply text and the care log.
#[derive(Debug, Clone, PartialEq)]
pub struct CareOutcome {
    pub kind: CareKind,
    pub before: StatusView,
    pub after: StatusView,
    pub stats_before: Stats,
    pub stats_after: Stats,
    pub types_added: Vec<(Element, f32)>,
    /// "ごはん <food>" with a food not in the table.
    pub unknown_food: bool,
    /// Food group key (feed only), see [`crate::food::FoodEffect::key`].
    pub food: Option<&'static str>,
    /// Play key (play only), from plays.toml.
    pub play: Option<&'static str>,
    /// "あそぶ <play>" with a word that names no play (a random one was done).
    pub unknown_play: bool,
    pub next_care_at: Timestamp,
}

/// Request details that come from the event.
#[derive(Debug, Clone, Copy)]
pub struct CareRequest<'a> {
    pub pubkey: &'a str,
    pub kind: CareKind,
    pub food: Option<&'a str>,
    /// Optional play word for "あそぶ <play>".
    pub play: Option<&'a str>,
    /// Picks the play when none (or an unknown one) is named; derived from
    /// the event id so a replay picks the same.
    pub roll: u64,
    /// Event `created_at`.
    pub sent_at: Timestamp,
    pub now: Timestamp,
}

/// Checks every rule without changing anything.
pub fn check(
    m: &Monster,
    room: &Room,
    req: &CareRequest,
    counts: &dyn Fn(&str) -> bool,
) -> Result<Liveliness, Refusal> {
    let now = req.now;
    if now.saturating_sub(req.sent_at) > MAX_DELAY {
        return Err(Refusal::TooLate);
    }
    let is_egg = m.stage == Stage::Egg;
    if is_egg != (req.kind == CareKind::Warm) {
        return Err(Refusal::WrongStage { stage: m.stage });
    }
    let lim = &m.care_limits;
    if let Some(t) = lim.last_room_care.filter(|t| now < t + ROOM_INTERVAL) {
        return Err(Refusal::RoomCooldown {
            remaining: t + ROOM_INTERVAL - now,
        });
    }
    if let Some(t) = lim
        .last_by_person
        .get(req.pubkey)
        .filter(|&&t| now < t + PERSON_INTERVAL)
    {
        return Err(Refusal::PersonCooldown {
            remaining: t + PERSON_INTERVAL - now,
        });
    }
    if req.kind == CareKind::Snack
        && lim.snacks.0 == local_day(now)
        && lim.snacks.1 >= SNACKS_PER_DAY
    {
        return Err(Refusal::SnackLimit);
    }
    // Care only waits for time: someone alone can raise a nosmon. How lively
    // the room is still shapes growth (see `apply`).
    Ok(room.liveliness(now, counts))
}

/// Checks and, when allowed, applies a care.
pub fn care(
    m: &mut Monster,
    room: &Room,
    req: &CareRequest,
    counts: &dyn Fn(&str) -> bool,
) -> Result<CareOutcome, Refusal> {
    let live = check(m, room, req, counts)?;
    Ok(apply(m, req, live))
}

fn apply(m: &mut Monster, req: &CareRequest, live: Liveliness) -> CareOutcome {
    let table = care_table();
    let chosen = (req.kind == CareKind::Play).then(|| choose_play(req.play, req.roll));
    let eff = chosen.map_or(table.effect(req.kind), |c| &c.play.effect);
    let now = req.now;
    let before = m.status.rounded();
    let stats_before = m.stats;

    let s = &mut m.status;
    if eff.toilet_reset {
        s.toilet = 0.0;
    }
    s.hunger += eff.hunger;
    s.mood += eff.mood;
    s.clean += eff.clean;
    s.toilet += eff.toilet;
    s.warmth += eff.warmth;
    let same_carer = m.care_limits.last_carer.as_deref() == Some(req.pubkey);
    s.bond += if same_carer { 1.0 } else { 2.0 };
    s.clamp_all();

    m.stats.add(StatKind::Hp, eff.hp);
    m.stats.add(StatKind::Spd, eff.spd);
    if req.kind != CareKind::Warm {
        m.stats.add(StatKind::Int, int_gain(live.speakers));
    }
    m.stats.add(StatKind::Int, eff.int);
    m.plumpness += eff.plumpness;

    let mut types_added: Vec<(Element, f32)> = eff
        .types
        .iter()
        .filter_map(|k| element_from_key(k))
        .map(|e| (e, table.type_points))
        .collect();
    let mut unknown_food = false;
    let mut food = None;
    if req.kind == CareKind::Feed {
        let f = lookup_food(req.food);
        unknown_food = f.unknown;
        food = Some(f.key);
        types_added.extend(f.types.iter().map(|&e| (e, f.points)));
    }
    match local_hour(now) {
        22..=23 | 0..=4 => types_added.push((Element::Dark, table.night_points)),
        5..=8 => types_added.push((Element::Light, table.morning_points)),
        _ => {}
    }
    for &(e, p) in &types_added {
        m.types.add(e, p);
    }

    record(m, req, live);
    CareOutcome {
        kind: req.kind,
        before,
        after: m.status.rounded(),
        stats_before,
        stats_after: m.stats,
        types_added,
        unknown_food,
        food,
        play: chosen.map(|c| c.play.key.as_str()),
        unknown_play: chosen.is_some_and(|c| c.unknown),
        next_care_at: now + ROOM_INTERVAL,
    }
}

/// かしこさ +1..3 by the number of recent speakers.
pub fn int_gain(speakers: usize) -> u32 {
    (speakers.saturating_sub(LIVELY_MIN_SPEAKERS) as u32 + 1).min(3)
}

fn record(m: &mut Monster, req: &CareRequest, live: Liveliness) {
    let now = req.now;
    if req.kind == CareKind::Warm {
        m.warm_count += 1;
        m.stage_log.warmers.insert(req.pubkey.to_owned());
    }
    *m.stage_log.cares.entry(req.kind).or_insert(0) += 1;
    m.stage_log.speaker_sum += live.speakers as u32;
    *m.carers.entry(req.pubkey.to_owned()).or_insert(0) += 1;
    m.times.last_care_at = Some(now);
    let lim = &mut m.care_limits;
    lim.last_room_care = Some(now);
    lim.last_by_person.insert(req.pubkey.to_owned(), now);
    lim.last_carer = Some(req.pubkey.to_owned());
    if req.kind == CareKind::Snack {
        let day = local_day(now);
        lim.snacks = if lim.snacks.0 == day {
            (day, lim.snacks.1 + 1)
        } else {
            (day, 1)
        };
    }
}

/// When the next care is possible in the current room.
pub fn next_care_at(m: &Monster, now: Timestamp) -> Timestamp {
    m.care_limits
        .last_room_care
        .map_or(now, |t| (t + ROOM_INTERVAL).max(now))
}
