//! Elemental type scores: decay, primary/secondary choice with hysteresis.

use nosmon_art::{Element, Types};
use serde::Serialize;

use crate::clock::{Timestamp, DAY};

/// Scores halve every 7 days.
pub const HALF_LIFE: u64 = 7 * DAY;
/// A challenger must beat the current primary by 15% to take over.
pub const SWITCH_MARGIN: f32 = 1.15;
/// The secondary shows when it reaches 60% of the primary.
pub const SECONDARY_RATIO: f32 = 0.6;

/// Per-element score (index = `Element::index`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TypeScores {
    pub scores: [f32; Element::COUNT],
    pub primary: Option<Element>,
}

impl TypeScores {
    pub fn get(&self, e: Element) -> f32 {
        self.scores[e.index()]
    }

    pub fn add(&mut self, e: Element, amount: f32) {
        let s = &mut self.scores[e.index()];
        *s = (*s + amount).max(0.0);
    }

    /// Exponential decay over `elapsed` seconds.
    pub fn decay(&mut self, elapsed: u64) {
        if elapsed == 0 {
            return;
        }
        let factor = 0.5f32.powf(elapsed as f32 / HALF_LIFE as f32);
        for s in &mut self.scores {
            *s *= factor;
        }
    }

    /// Highest-scoring element; ties keep `Element::ALL` order.
    fn leader(&self, skip: Option<Element>) -> Option<Element> {
        let mut best: Option<(Element, f32)> = None;
        for &e in Element::ALL {
            let s = self.get(e);
            if Some(e) == skip || s <= 0.0 {
                continue;
            }
            if best.is_none_or(|(_, b)| s > b) {
                best = Some((e, s));
            }
        }
        best.map(|(e, _)| e)
    }

    /// Re-decides the primary (daily at 0:00 and on stage change).
    /// Returns the new primary when it changed.
    pub fn review(&mut self) -> Option<Element> {
        let top = self.leader(None)?;
        match self.primary {
            None => {
                self.primary = Some(top);
                Some(top)
            }
            Some(cur) if top != cur && self.get(top) >= self.get(cur) * SWITCH_MARGIN => {
                self.primary = Some(top);
                Some(top)
            }
            Some(_) => None,
        }
    }

    pub fn primary_or_normal(&self) -> Element {
        self.primary.unwrap_or(Element::Normal)
    }

    /// Runner-up when it scores at least 60% of the primary.
    pub fn visible_secondary(&self) -> Option<Element> {
        let p = self.primary?;
        let second = self.leader(Some(p))?;
        let ps = self.get(p);
        (ps > 0.0 && self.get(second) >= ps * SECONDARY_RATIO).then_some(second)
    }

    /// Render input for nosmon-art.
    pub fn types(&self) -> Types {
        Types {
            primary: self.primary_or_normal(),
            secondary: self.visible_secondary(),
        }
    }

    pub fn view(&self) -> TypesView {
        TypesView {
            primary: element_key(self.primary_or_normal()),
            secondary: self.visible_secondary().map(element_key),
            scores: Element::ALL
                .iter()
                .map(|&e| (element_key(e), (self.get(e) * 10.0).round() / 10.0))
                .collect(),
        }
    }
}

/// `types` object of the state event content.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TypesView {
    pub primary: &'static str,
    pub secondary: Option<&'static str>,
    pub scores: std::collections::BTreeMap<&'static str, f32>,
}

/// Lowercase key used in data files and JSON.
pub fn element_key(e: Element) -> &'static str {
    match e {
        Element::Grass => "grass",
        Element::Thunder => "thunder",
        Element::Water => "water",
        Element::Fire => "fire",
        Element::Wind => "wind",
        Element::Earth => "earth",
        Element::Flying => "flying",
        Element::Robo => "robo",
        Element::Ice => "ice",
        Element::Light => "light",
        Element::Dark => "dark",
        Element::Normal => "normal",
    }
}

pub fn element_from_key(key: &str) -> Option<Element> {
    Element::ALL
        .iter()
        .copied()
        .find(|&e| element_key(e) == key)
}

/// Japanese display name.
pub fn element_ja(e: Element) -> &'static str {
    match e {
        Element::Grass => "草",
        Element::Thunder => "雷",
        Element::Water => "水",
        Element::Fire => "炎",
        Element::Wind => "風",
        Element::Earth => "土",
        Element::Flying => "飛行",
        Element::Robo => "ロボ",
        Element::Ice => "氷",
        Element::Light => "光",
        Element::Dark => "闇",
        Element::Normal => "ふつう",
    }
}

/// Whether `at` is past the local midnight after `last`.
pub fn crossed_midnight(last: Timestamp, at: Timestamp) -> bool {
    crate::clock::local_day(at) > crate::clock::local_day(last)
}
