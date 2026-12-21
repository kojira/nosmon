//! Serializable mirror of `nosmon_core::monster::Monster` for the log.

use std::collections::BTreeMap;

use nosmon_art::{Build, Element, Genome, Lineage, Stage};
use nosmon_core::monster::{
    Branch, CareKind, CareLimits, Location, Monster, RunawayState, StageLog, Times,
};
use nosmon_core::stats::{StatKind, Stats, Status};
use nosmon_core::types::TypeScores;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MonsterSnap {
    pub id: String,
    pub name: String,
    pub genome_seed: u64,
    pub lineage: String,
    pub stage: String,
    pub branch: Option<String>,
    pub build: Option<String>,
    pub title: Option<String>,
    pub venerable: bool,
    pub neck_hint: bool,
    pub type_scores: Vec<f32>,
    pub type_primary: Option<String>,
    pub stats: [u32; 3],
    /// hunger, mood, clean, toilet, bond, warmth
    pub status: [f32; 6],
    pub home: String,
    /// "home", "visiting" or "lab".
    pub location: String,
    pub location_room: Option<String>,
    pub location_since: Option<u64>,
    pub times: [u64; 4],
    pub last_care_at: Option<u64>,
    pub warm_count: u32,
    pub plumpness: u32,
    pub log_cares: BTreeMap<String, u32>,
    pub log_warmers: Vec<String>,
    pub log_speaker_sum: u32,
    pub log_wellbeing: [f32; 2],
    pub last_room_care: Option<u64>,
    pub last_by_person: BTreeMap<String, u64>,
    pub last_carer: Option<String>,
    #[serde(default)]
    pub care_window: (u64, u32),
    pub snacks: (u64, u32),
    pub lonely_since: Option<u64>,
    pub warnings_sent: u8,
    pub content_since: Option<u64>,
    pub pickups: BTreeMap<String, u64>,
    pub send_homes: Vec<String>,
    /// Lab adoption votes: room → pubkey → time.
    #[serde(default)]
    pub adoptions: BTreeMap<String, BTreeMap<String, u64>>,
    pub carers: BTreeMap<String, u32>,
}

pub fn care_key(k: CareKind) -> &'static str {
    match k {
        CareKind::Warm => "warm",
        CareKind::Feed => "feed",
        CareKind::Snack => "snack",
        CareKind::Toilet => "toilet",
        CareKind::Bath => "bath",
        CareKind::Play => "play",
    }
}

fn care_from(s: &str) -> Option<CareKind> {
    use CareKind::*;
    [Warm, Feed, Snack, Toilet, Bath, Play]
        .into_iter()
        .find(|k| care_key(*k) == s)
}

fn stat_key(k: StatKind) -> &'static str {
    match k {
        StatKind::Hp => "hp",
        StatKind::Int => "int",
        StatKind::Spd => "spd",
    }
}

fn stat_from(s: &str) -> Option<StatKind> {
    [StatKind::Hp, StatKind::Int, StatKind::Spd]
        .into_iter()
        .find(|k| stat_key(*k) == s)
}

fn branch_key(b: Branch) -> &'static str {
    match b {
        Branch::Lively => "lively",
        Branch::Mellow => "mellow",
    }
}

fn branch_from(s: &str) -> Option<Branch> {
    [Branch::Lively, Branch::Mellow]
        .into_iter()
        .find(|b| branch_key(*b) == s)
}

impl MonsterSnap {
    pub fn from_monster(m: &Monster) -> Self {
        let s = &m.status;
        let (location, location_room, location_since) = match &m.location {
            Location::Home => ("home", None, None),
            Location::Visiting { room, since } => ("visiting", Some(room.clone()), Some(*since)),
            Location::Lab { room, since } => ("lab", Some(room.clone()), Some(*since)),
        };
        MonsterSnap {
            id: m.id.clone(),
            name: m.name.clone(),
            genome_seed: m.genome.seed,
            lineage: m.lineage.name().to_owned(),
            stage: m.stage.name().to_owned(),
            branch: m.branch.map(|b| branch_key(b).to_owned()),
            build: m.build.map(|b| b.name().to_owned()),
            title: m.title.map(|t| stat_key(t).to_owned()),
            venerable: m.venerable,
            neck_hint: m.neck_hint,
            type_scores: m.types.scores.to_vec(),
            type_primary: m.types.primary.map(|e| e.name().to_owned()),
            stats: [m.stats.hp, m.stats.int, m.stats.spd],
            status: [s.hunger, s.mood, s.clean, s.toilet, s.bond, s.warmth],
            home: m.home.clone(),
            location: location.to_owned(),
            location_room,
            location_since,
            times: [
                m.times.born_at,
                m.times.last_tick_at,
                m.times.stage_elapsed,
                m.times.last_review_day,
            ],
            last_care_at: m.times.last_care_at,
            warm_count: m.warm_count,
            plumpness: m.plumpness,
            log_cares: m
                .stage_log
                .cares
                .iter()
                .map(|(k, v)| (care_key(*k).to_owned(), *v))
                .collect(),
            log_warmers: m.stage_log.warmers.iter().cloned().collect(),
            log_speaker_sum: m.stage_log.speaker_sum,
            log_wellbeing: [m.stage_log.wellbeing_sum, m.stage_log.wellbeing_hours],
            last_room_care: m.care_limits.last_room_care,
            last_by_person: m.care_limits.last_by_person.clone(),
            last_carer: m.care_limits.last_carer.clone(),
            care_window: m.care_limits.window,
            snacks: m.care_limits.snacks,
            lonely_since: m.runaway.lonely_since,
            warnings_sent: m.runaway.warnings_sent,
            content_since: m.runaway.content_since,
            pickups: m.runaway.pickups.clone(),
            send_homes: m.runaway.send_homes.iter().cloned().collect(),
            adoptions: m.runaway.adoptions.clone(),
            carers: m.carers.clone(),
        }
    }

    pub fn to_monster(&self) -> Option<Monster> {
        let mut scores = [0f32; Element::COUNT];
        for (dst, src) in scores.iter_mut().zip(&self.type_scores) {
            *dst = *src;
        }
        let location = match (self.location.as_str(), &self.location_room) {
            ("visiting", Some(room)) => Location::Visiting {
                room: room.clone(),
                since: self.location_since?,
            },
            ("lab", Some(room)) => Location::Lab {
                room: room.clone(),
                since: self.location_since?,
            },
            _ => Location::Home,
        };
        let [hunger, mood, clean, toilet, bond, warmth] = self.status;
        Some(Monster {
            id: self.id.clone(),
            name: self.name.clone(),
            genome: Genome::from_seed(self.genome_seed),
            lineage: Lineage::parse(&self.lineage)?,
            stage: Stage::parse(&self.stage)?,
            branch: self.branch.as_deref().and_then(branch_from),
            build: self.build.as_deref().and_then(Build::parse),
            title: self.title.as_deref().and_then(stat_from),
            venerable: self.venerable,
            neck_hint: self.neck_hint,
            types: TypeScores {
                scores,
                primary: self.type_primary.as_deref().and_then(Element::parse),
            },
            stats: Stats {
                hp: self.stats[0],
                int: self.stats[1],
                spd: self.stats[2],
            },
            status: Status {
                hunger,
                mood,
                clean,
                toilet,
                bond,
                warmth,
            },
            home: self.home.clone(),
            location,
            times: Times {
                born_at: self.times[0],
                last_tick_at: self.times[1],
                stage_elapsed: self.times[2],
                last_care_at: self.last_care_at,
                last_review_day: self.times[3],
            },
            warm_count: self.warm_count,
            plumpness: self.plumpness,
            stage_log: StageLog {
                cares: self
                    .log_cares
                    .iter()
                    .filter_map(|(k, v)| Some((care_from(k)?, *v)))
                    .collect(),
                warmers: self.log_warmers.iter().cloned().collect(),
                speaker_sum: self.log_speaker_sum,
                wellbeing_sum: self.log_wellbeing[0],
                wellbeing_hours: self.log_wellbeing[1],
            },
            care_limits: CareLimits {
                last_room_care: self.last_room_care,
                last_by_person: self.last_by_person.clone(),
                last_carer: self.last_carer.clone(),
                window: self.care_window,
                snacks: self.snacks,
            },
            runaway: RunawayState {
                lonely_since: self.lonely_since,
                warnings_sent: self.warnings_sent,
                content_since: self.content_since,
                pickups: self.pickups.clone(),
                send_homes: self.send_homes.iter().cloned().collect(),
                adoptions: self.adoptions.clone(),
            },
            carers: self.carers.clone(),
        })
    }
}
