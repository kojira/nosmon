//! The monster's full rule state.

use std::collections::{BTreeMap, BTreeSet};

use nosmon_art::{Build, Genome, Lineage, Stage};

use crate::clock::Timestamp;
use crate::stats::{StatKind, Stats, Status};
use crate::types::TypeScores;

/// Larva branch decided at hatching by how many people warmed the egg.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Branch {
    /// にぎやか系
    Lively,
    /// まったり系
    Mellow,
}

/// Where the monster physically is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Location {
    Home,
    /// Ran away and is staying in `room` (another monster's room or the lab).
    Visiting {
        room: String,
        since: Timestamp,
    },
    /// Taken in by the lab after 14 days away; the home room is released.
    Lab {
        room: String,
        since: Timestamp,
    },
}

/// Care kinds that are logged and counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CareKind {
    Warm,
    Feed,
    Snack,
    Toilet,
    Bath,
    Play,
}

/// Per-stage tallies used by evolution.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StageLog {
    pub cares: BTreeMap<CareKind, u32>,
    pub warmers: BTreeSet<String>,
    /// Sum of lively speakers seen at each care.
    pub speaker_sum: u32,
    /// Wellbeing integrated over counted hours.
    pub wellbeing_sum: f32,
    pub wellbeing_hours: f32,
}

impl StageLog {
    pub fn total_cares(&self) -> u32 {
        self.cares.values().sum()
    }

    pub fn share(&self, kind: CareKind) -> f32 {
        let total = self.total_cares();
        if total == 0 {
            return 0.0;
        }
        *self.cares.get(&kind).unwrap_or(&0) as f32 / total as f32
    }

    pub fn avg_speakers(&self) -> f32 {
        let total = self.total_cares();
        if total == 0 {
            return 0.0;
        }
        self.speaker_sum as f32 / total as f32
    }

    pub fn avg_wellbeing(&self) -> Option<f32> {
        (self.wellbeing_hours > 0.0).then(|| self.wellbeing_sum / self.wellbeing_hours)
    }
}

/// Care spacing state for the room the monster is currently in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CareLimits {
    pub last_room_care: Option<Timestamp>,
    pub last_by_person: BTreeMap<String, Timestamp>,
    pub last_carer: Option<String>,
    /// (start, count) of the cares in the current window, see
    /// [`crate::care::CARES_PER_WINDOW`].
    pub window: (Timestamp, u32),
    /// (local day, count) of snacks.
    pub snacks: (u64, u32),
}

/// Loneliness / runaway / return timers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunawayState {
    /// When mood and bond both fell under 20 (continuously since).
    pub lonely_since: Option<Timestamp>,
    pub warnings_sent: u8,
    /// When mood and bond both reached 60 while visiting.
    pub content_since: Option<Timestamp>,
    /// Pickup requests in the visiting room: pubkey → time.
    pub pickups: BTreeMap<String, Timestamp>,
    /// "おかえり" from residents of the visiting room.
    pub send_homes: BTreeSet<String>,
    /// While at the lab: "おむかえ" from other rooms, room → pubkey → time.
    pub adoptions: BTreeMap<String, BTreeMap<String, Timestamp>>,
}

/// Counted time (excluding dormancy, visiting and bot downtime).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Times {
    pub born_at: Timestamp,
    pub last_tick_at: Timestamp,
    /// Seconds counted toward the current stage.
    pub stage_elapsed: u64,
    pub last_care_at: Option<Timestamp>,
    /// Local day of the last daily type review.
    pub last_review_day: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Monster {
    pub id: String,
    pub name: String,
    pub genome: Genome,
    pub lineage: Lineage,
    pub stage: Stage,
    pub branch: Option<Branch>,
    pub build: Option<Build>,
    /// Elder title: the highest ability at the time of aging.
    pub title: Option<StatKind>,
    /// Elder stage finished; stays as 長老.
    pub venerable: bool,
    pub neck_hint: bool,
    pub types: TypeScores,
    pub stats: Stats,
    pub status: Status,
    pub home: String,
    pub location: Location,
    pub times: Times,
    pub warm_count: u32,
    /// Raised by snacks (太りやすさ); biases nothing yet beyond display.
    pub plumpness: u32,
    pub stage_log: StageLog,
    pub care_limits: CareLimits,
    pub runaway: RunawayState,
    /// Lifetime care counts per person (for top_carers).
    pub carers: BTreeMap<String, u32>,
}

impl Monster {
    /// A freshly named egg.
    pub fn new_egg(id: &str, name: &str, genome: Genome, home: &str, now: Timestamp) -> Self {
        Monster {
            id: id.to_owned(),
            name: name.to_owned(),
            genome,
            lineage: Lineage::Standard,
            stage: Stage::Egg,
            branch: None,
            build: None,
            title: None,
            venerable: false,
            neck_hint: false,
            types: TypeScores::default(),
            stats: Stats::default(),
            status: Status::default(),
            home: home.to_owned(),
            location: Location::Home,
            times: Times {
                born_at: now,
                last_tick_at: now,
                last_review_day: crate::clock::local_day(now),
                ..Default::default()
            },
            warm_count: 0,
            plumpness: 0,
            stage_log: StageLog::default(),
            care_limits: CareLimits::default(),
            runaway: RunawayState::default(),
            carers: BTreeMap::new(),
        }
    }

    /// Room id the monster is currently in.
    pub fn current_room(&self) -> &str {
        match &self.location {
            Location::Home => &self.home,
            Location::Visiting { room, .. } | Location::Lab { room, .. } => room,
        }
    }

    pub fn is_away(&self) -> bool {
        !matches!(self.location, Location::Home)
    }

    /// True while this monster prevents a new seeding in `room`.
    pub fn blocks_seeding_in(&self, room: &str) -> bool {
        self.home == room && !matches!(self.location, Location::Lab { .. })
    }

    /// Top carers, most cares first, at most `n`.
    pub fn top_carers(&self, n: usize) -> Vec<(String, u32)> {
        let mut v: Vec<(String, u32)> = self.carers.iter().map(|(k, c)| (k.clone(), *c)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }

    /// Call when the bot starts again: time while it was stopped is skipped.
    /// Every absolute timer moves forward by the downtime.
    pub fn resume(&mut self, now: Timestamp) {
        let offset = now.saturating_sub(self.times.last_tick_at);
        self.shift_timers(offset);
        self.times.last_tick_at = self.times.last_tick_at.max(now);
    }

    /// Moves every absolute timer `offset` seconds later, so a span of
    /// time (bot downtime, dormancy) is not counted by any of them.
    pub fn shift_timers(&mut self, offset: u64) {
        if offset == 0 {
            return;
        }
        let add = |t: &mut Timestamp| *t += offset;
        match &mut self.location {
            Location::Home => {}
            Location::Visiting { since, .. } | Location::Lab { since, .. } => add(since),
        }
        add(&mut self.times.born_at);
        let lim = &mut self.care_limits;
        let r = &mut self.runaway;
        [
            &mut self.times.last_care_at,
            &mut lim.last_room_care,
            &mut r.lonely_since,
            &mut r.content_since,
        ]
        .into_iter()
        .flatten()
        .for_each(add);
        lim.last_by_person.values_mut().for_each(add);
        if lim.window.1 > 0 {
            add(&mut lim.window.0);
        }
        r.pickups.values_mut().for_each(add);
        r.adoptions
            .values_mut()
            .flat_map(|v| v.values_mut())
            .for_each(add);
    }
}
