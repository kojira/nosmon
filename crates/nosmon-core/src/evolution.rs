//! Branching at stage changes, driven by data/evolution.toml.

use std::sync::OnceLock;

use nosmon_art::{Build, Element, Lineage};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::monster::{Branch, CareKind, StageLog};
use crate::stats::{StatKind, Stats};
use crate::types::element_from_key;

#[derive(Debug, Deserialize)]
pub struct EvolutionTable {
    pub larva: LarvaRule,
    pub adult: AdultRule,
    pub ostrich: OstrichRule,
}

#[derive(Debug, Deserialize)]
pub struct LarvaRule {
    pub lively_min_warmers: usize,
}

#[derive(Debug, Deserialize)]
pub struct AdultRule {
    pub min_cares: u32,
    pub min_wellbeing: f32,
    pub feed_share: f32,
    pub play_share: f32,
    pub clever_speakers: f32,
}

#[derive(Debug, Deserialize)]
pub struct OstrichRule {
    pub play_share: f32,
    pub chance_percent: u32,
    pub hint_play_share: f32,
    pub excluded_types: Vec<String>,
}

pub fn table() -> &'static EvolutionTable {
    static TABLE: OnceLock<EvolutionTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../data/evolution.toml"))
            .expect("data/evolution.toml is valid")
    })
}

/// Egg → larva: many warmers → lively, otherwise mellow.
pub fn larva_branch(log: &StageLog) -> Branch {
    if log.warmers.len() >= table().larva.lively_min_warmers {
        Branch::Lively
    } else {
        Branch::Mellow
    }
}

/// Larva → adult body build (standard lineage).
pub fn adult_build(log: &StageLog, stats: &Stats) -> Build {
    let r = &table().adult;
    let wellbeing = log.avg_wellbeing().unwrap_or(0.0);
    if log.total_cares() < r.min_cares || wellbeing < r.min_wellbeing {
        Build::Sulky
    } else if log.share(CareKind::Feed) >= r.feed_share {
        Build::Sturdy
    } else if log.share(CareKind::Play) >= r.play_share {
        Build::Nimble
    } else if log.avg_speakers() >= r.clever_speakers {
        Build::Clever
    } else {
        match stats.highest() {
            StatKind::Hp => Build::Sturdy,
            StatKind::Int => Build::Clever,
            StatKind::Spd => Build::Nimble,
        }
    }
}

fn type_allows_ostrich(primary: Element) -> bool {
    !table()
        .ostrich
        .excluded_types
        .iter()
        .any(|k| element_from_key(k) == Some(primary))
}

/// All ostrich conditions except the 70% roll.
pub fn ostrich_eligible(log: &StageLog, stats: &Stats, primary: Element) -> bool {
    log.share(CareKind::Play) >= table().ostrich.play_share
        && stats.spd_is_highest()
        && type_allows_ostrich(primary)
}

/// Larva shows a slightly longer neck when close to the ostrich conditions.
pub fn neck_hint(log: &StageLog, stats: &Stats, primary: Element) -> bool {
    log.total_cares() > 0
        && log.share(CareKind::Play) >= table().ostrich.hint_play_share
        && stats.spd >= stats.hp.max(stats.int)
        && type_allows_ostrich(primary)
}

/// Deterministic roll in 0..100 for the monster, so the result is
/// reproducible from its id and genome seed.
pub fn ostrich_roll(monster_id: &str, genome_seed: u64) -> u32 {
    let mut h = Sha256::new();
    h.update(b"nosmon/ostrich/");
    h.update(monster_id.as_bytes());
    h.update(genome_seed.to_be_bytes());
    let d = h.finalize();
    u32::from_be_bytes([d[0], d[1], d[2], d[3]]) % 100
}

/// Larva → adult: lineage and build. `roll` is 0..100 (see [`ostrich_roll`]).
pub fn adult_form(log: &StageLog, stats: &Stats, primary: Element, roll: u32) -> (Lineage, Build) {
    if ostrich_eligible(log, stats, primary) {
        if roll < table().ostrich.chance_percent {
            return (Lineage::Ostrich, Build::Nimble);
        }
        return (Lineage::Standard, Build::Nimble);
    }
    (Lineage::Standard, adult_build(log, stats))
}

/// Adult → elder title: the highest ability.
pub fn elder_title(stats: &Stats) -> StatKind {
    stats.highest()
}
