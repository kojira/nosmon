//! Permanent abilities and decaying condition values.

use serde::Serialize;

pub const STAT_MAX: u32 = 999;
pub const STATUS_MAX: f32 = 100.0;

/// Abilities that only grow: たいりょく, かしこさ, すばやさ (0..=999).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct Stats {
    pub hp: u32,
    pub int: u32,
    pub spd: u32,
}

/// Which ability is highest; ties favour hp, then int.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatKind {
    Hp,
    Int,
    Spd,
}

impl Stats {
    pub fn add(&mut self, kind: StatKind, amount: u32) {
        let slot = match kind {
            StatKind::Hp => &mut self.hp,
            StatKind::Int => &mut self.int,
            StatKind::Spd => &mut self.spd,
        };
        *slot = (*slot + amount).min(STAT_MAX);
    }

    pub fn highest(&self) -> StatKind {
        if self.hp >= self.int && self.hp >= self.spd {
            StatKind::Hp
        } else if self.int >= self.spd {
            StatKind::Int
        } else {
            StatKind::Spd
        }
    }

    /// True when spd is strictly the highest ability.
    pub fn spd_is_highest(&self) -> bool {
        self.spd > self.hp && self.spd > self.int
    }
}

/// Condition values, 0..=100. Toilet rises over time (higher is worse).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Status {
    pub hunger: f32,
    pub mood: f32,
    pub clean: f32,
    pub toilet: f32,
    pub bond: f32,
    pub warmth: f32,
}

impl Default for Status {
    fn default() -> Self {
        Status {
            hunger: 80.0,
            mood: 70.0,
            clean: 80.0,
            toilet: 0.0,
            bond: 30.0,
            warmth: 50.0,
        }
    }
}

pub fn clamp_status(v: f32) -> f32 {
    v.clamp(0.0, STATUS_MAX)
}

impl Status {
    pub fn clamp_all(&mut self) {
        for v in [
            &mut self.hunger,
            &mut self.mood,
            &mut self.clean,
            &mut self.toilet,
            &mut self.bond,
            &mut self.warmth,
        ] {
            *v = clamp_status(*v);
        }
    }

    /// Average of the "good" values used by evolution (toilet inverted).
    pub fn wellbeing(&self) -> f32 {
        (self.hunger + self.mood + self.clean + (STATUS_MAX - self.toilet)) / 4.0
    }

    /// Status rounded for display / JSON.
    pub fn rounded(&self) -> StatusView {
        let r = |v: f32| v.round() as u8;
        StatusView {
            hunger: r(self.hunger),
            mood: r(self.mood),
            clean: r(self.clean),
            toilet: r(self.toilet),
            bond: r(self.bond),
            warmth: r(self.warmth),
        }
    }
}

/// Integer snapshot of [`Status`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct StatusView {
    pub hunger: u8,
    pub mood: u8,
    pub clean: u8,
    pub toilet: u8,
    pub bond: u8,
    pub warmth: u8,
}
