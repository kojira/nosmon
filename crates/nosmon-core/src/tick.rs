//! Advancing time: decay, warmth, stage changes, dormancy, runaway timers.

use nosmon_art::{Build, Element, Lineage, Stage};

use crate::clock::{local_day, Timestamp, DAY, HOUR, MINUTE};
use crate::evolution::{adult_form, elder_title, larva_branch, neck_hint, ostrich_roll};
use crate::monster::{Branch, Monster, StageLog};
use crate::runaway;
use crate::stats::StatKind;

pub const EGG_TIME: u64 = 48 * HOUR;
/// Shortest incubation when one person warms the egg.
pub const EGG_MIN_TIME: u64 = 24 * HOUR;
/// Each more person who warms lowers that floor by this much...
pub const WARMER_LOWERS_MIN: u64 = 3 * HOUR;
/// ...down to this.
pub const EGG_FLOOR: u64 = 12 * HOUR;
/// Each warming shortens incubation by this much (down to the minimum).
pub const WARM_SHORTENS: u64 = 2 * HOUR;
pub const LARVA_TIME: u64 = 5 * DAY;
pub const ADULT_TIME: u64 = 14 * DAY;
pub const ELDER_TIME: u64 = 7 * DAY;
/// Bond starts to drop after this long without care.
pub const NEGLECT_AFTER: u64 = 12 * HOUR;
/// Integration step; keeps threshold effects close to hourly rules.
const STEP: u64 = 10 * MINUTE;

/// What happened during a tick, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum TickEvent {
    Hatched {
        branch: Branch,
    },
    BecameAdult {
        lineage: Lineage,
        build: Build,
    },
    BecameElder {
        title: StatKind,
    },
    Venerable,
    /// Larva started to show a longer neck.
    NeckHint,
    TypeChanged {
        primary: Element,
    },
    /// Mood and bond under 20; `nth` is 1 or 2.
    LonelyWarning {
        nth: u8,
    },
    /// 24h lonely: the caller picks a destination and calls `runaway::run_away`.
    RunawayDue,
    ReturnedHome {
        reason: runaway::ReturnReason,
    },
    TakenToLab,
}

/// Inputs for one tick that the rules cannot know themselves.
#[derive(Debug, Clone, Copy)]
pub struct TickContext<'a> {
    pub now: Timestamp,
    /// The room the monster is in has had no speech for 72h.
    pub dormant: bool,
    pub lab_room: &'a str,
}

/// Required incubation for the warm count and the number of different people
/// who warmed: the more people, the earlier the egg can hatch.
pub fn egg_time(warm_count: u32, warmers: usize) -> u64 {
    let more = warmers.saturating_sub(1) as u64;
    let min = EGG_MIN_TIME
        .saturating_sub(WARMER_LOWERS_MIN * more)
        .max(EGG_FLOOR);
    EGG_TIME
        .saturating_sub(WARM_SHORTENS * warm_count as u64)
        .max(min)
}

fn stage_length(m: &Monster) -> Option<u64> {
    match m.stage {
        Stage::Egg => Some(egg_time(m.warm_count, m.stage_log.warmers.len())),
        Stage::Larva => Some(LARVA_TIME),
        Stage::Adult => Some(ADULT_TIME),
        Stage::Elder if !m.venerable => Some(ELDER_TIME),
        Stage::Elder => None,
    }
}

/// Advances `m` to `ctx.now`. Bot downtime must be skipped with
/// [`Monster::resume`] before calling.
pub fn tick(m: &mut Monster, ctx: &TickContext) -> Vec<TickEvent> {
    let mut events = Vec::new();
    let mut t = m.times.last_tick_at;
    while t < ctx.now {
        let dt = STEP.min(ctx.now - t);
        t += dt;
        m.types.decay(dt);
        if ctx.dormant {
            // Dormancy is not counted by any timer (lab, runaway, cooldowns).
            m.shift_timers(dt);
        } else {
            decay_status(m, t, dt);
            if !m.is_away() {
                m.times.stage_elapsed += dt;
                advance_stage(m, &mut events);
            }
            runaway::step(m, ctx.lab_room, t, &mut events);
        }
        if local_day(t) > m.times.last_review_day {
            m.times.last_review_day = local_day(t);
            review_types(m, &mut events);
        }
    }
    m.times.last_tick_at = m.times.last_tick_at.max(ctx.now);
    events
}

fn decay_status(m: &mut Monster, now: Timestamp, dt: u64) {
    let h = dt as f32 / HOUR as f32;
    let s = &mut m.status;
    if m.stage == Stage::Egg {
        s.warmth -= 3.0 * h;
        s.clamp_all();
        return;
    }
    s.hunger -= 4.0 * h;
    let mood_rate = if s.hunger < 30.0 || s.clean < 30.0 {
        4.0
    } else {
        2.0
    };
    s.mood -= mood_rate * h;
    s.clean -= 2.0 * h;
    s.toilet += 5.0 * h;
    if s.toilet > 80.0 {
        s.clean -= 5.0 * h;
    }
    let since_care = now.saturating_sub(m.times.last_care_at.unwrap_or(m.times.born_at));
    if since_care > NEGLECT_AFTER {
        s.bond -= h;
    }
    s.clamp_all();
    m.stage_log.wellbeing_sum += s.wellbeing() * h;
    m.stage_log.wellbeing_hours += h;
}

fn review_types(m: &mut Monster, events: &mut Vec<TickEvent>) {
    if let Some(primary) = m.types.review() {
        events.push(TickEvent::TypeChanged { primary });
    }
}

fn advance_stage(m: &mut Monster, events: &mut Vec<TickEvent>) {
    if m.stage == Stage::Larva && !m.neck_hint {
        let primary = m.types.primary_or_normal();
        if neck_hint(&m.stage_log, &m.stats, primary) {
            m.neck_hint = true;
            events.push(TickEvent::NeckHint);
        }
    }
    let Some(len) = stage_length(m) else {
        return;
    };
    if m.times.stage_elapsed < len {
        return;
    }
    review_types(m, events);
    match m.stage {
        Stage::Egg => {
            let branch = larva_branch(&m.stage_log);
            m.branch = Some(branch);
            m.stage = Stage::Larva;
            events.push(TickEvent::Hatched { branch });
        }
        Stage::Larva => {
            let roll = ostrich_roll(&m.id, m.genome.seed);
            let primary = m.types.primary_or_normal();
            let (lineage, build) = adult_form(&m.stage_log, &m.stats, primary, roll);
            m.lineage = lineage;
            m.build = Some(build);
            m.stage = Stage::Adult;
            events.push(TickEvent::BecameAdult { lineage, build });
        }
        Stage::Adult => {
            let title = elder_title(&m.stats);
            m.title = Some(title);
            m.stage = Stage::Elder;
            events.push(TickEvent::BecameElder { title });
        }
        Stage::Elder => {
            m.venerable = true;
            events.push(TickEvent::Venerable);
        }
    }
    m.times.stage_elapsed = 0;
    m.stage_log = StageLog::default();
}
