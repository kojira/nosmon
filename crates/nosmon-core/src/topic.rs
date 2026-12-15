//! Topic scoring: how much a chat message leans toward each element.
//! The production scorer (embeddings) is supplied by the bot crate.

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use nosmon_art::Element;
use serde::Deserialize;

use crate::clock::{Timestamp, HOUR};
use crate::normalize::fold;
use crate::types::{element_from_key, TypeScores};

/// Messages shorter than this (in chars) are not scored.
pub const MIN_TOPIC_CHARS: usize = 5;
/// Topic points one person can add per hour.
pub const TOPIC_CAP_PER_HOUR: f32 = 3.0;

/// Scores a message. Returns (element, points) pairs; empty for "normal".
pub trait TopicScorer {
    fn score(&self, text: &str) -> Vec<(Element, f32)>;
}

/// True when the message should not be scored at all.
pub fn skip_topic(text: &str) -> bool {
    let t = text.trim();
    let url_only = !t.is_empty()
        && t.split_whitespace()
            .all(|w| w.starts_with("http://") || w.starts_with("https://"));
    t.chars().count() < MIN_TOPIC_CHARS || url_only || t.starts_with(['/', '!', '！'])
}

#[derive(Debug, Deserialize)]
struct TopicFile {
    points_per_hit: f32,
    words: BTreeMap<String, Vec<String>>,
}

/// Interim scorer: substring hits against data/topics.toml.
#[derive(Debug, Clone, Copy, Default)]
pub struct KeywordScorer;

fn topic_table() -> &'static Vec<(Element, f32, Vec<String>)> {
    static TABLE: OnceLock<Vec<(Element, f32, Vec<String>)>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let f: TopicFile =
            toml::from_str(include_str!("../data/topics.toml")).expect("data/topics.toml is valid");
        f.words
            .into_iter()
            .filter_map(|(k, w)| Some((element_from_key(&k)?, f.points_per_hit, w)))
            .collect()
    })
}

impl TopicScorer for KeywordScorer {
    fn score(&self, text: &str) -> Vec<(Element, f32)> {
        let t = fold(text);
        topic_table()
            .iter()
            .filter_map(|(e, pts, words)| {
                let hits = words.iter().filter(|w| t.contains(w.as_str())).count();
                (hits > 0).then_some((*e, *pts * hits as f32))
            })
            .collect()
    }
}

/// Per-person hourly cap on topic points.
#[derive(Debug, Clone, Default)]
pub struct TopicLimiter {
    used: HashMap<String, (u64, f32)>,
}

impl TopicLimiter {
    /// Points `pubkey` may still add this hour.
    pub fn remaining(&self, pubkey: &str, now: Timestamp) -> f32 {
        match self.used.get(pubkey) {
            Some(&(hour, used)) if hour == now / HOUR => (TOPIC_CAP_PER_HOUR - used).max(0.0),
            _ => TOPIC_CAP_PER_HOUR,
        }
    }

    /// Adds already scored `points` to `scores`, capped per person and hour.
    pub fn take(
        &mut self,
        pubkey: &str,
        points: &[(Element, f32)],
        now: Timestamp,
        scores: &mut TypeScores,
    ) -> f32 {
        let hour = now / HOUR;
        let entry = self.used.entry(pubkey.to_owned()).or_insert((hour, 0.0));
        if entry.0 != hour {
            *entry = (hour, 0.0);
        }
        let mut added = 0.0;
        for &(e, pts) in points {
            let take = pts.min((TOPIC_CAP_PER_HOUR - entry.1).max(0.0));
            if take > 0.0 {
                scores.add(e, take);
                entry.1 += take;
                added += take;
            }
        }
        added
    }

    /// Scores `text` from `pubkey` and adds capped points to `scores`.
    /// The text is only borrowed; nothing of it is kept. A person at the
    /// cap is not scored at all.
    pub fn apply(
        &mut self,
        scorer: &dyn TopicScorer,
        pubkey: &str,
        text: &str,
        now: Timestamp,
        scores: &mut TypeScores,
    ) -> f32 {
        if skip_topic(text) || self.remaining(pubkey, now) <= 0.0 {
            return 0.0;
        }
        let points = scorer.score(text);
        self.take(pubkey, &points, now, scores)
    }

    /// Forgets people whose hour has passed (keeps memory bounded).
    pub fn purge(&mut self, now: Timestamp) {
        let hour = now / HOUR;
        self.used.retain(|_, (h, _)| *h == hour);
    }

    pub fn tracked(&self) -> usize {
        self.used.len()
    }
}
