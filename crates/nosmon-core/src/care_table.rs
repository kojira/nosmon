//! Care effect table loaded from data/care.toml.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::monster::CareKind;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CareEffect {
    pub hunger: f32,
    pub mood: f32,
    pub clean: f32,
    pub toilet: f32,
    pub warmth: f32,
    pub toilet_reset: bool,
    pub hp: u32,
    pub spd: u32,
    /// かしこさ on top of the usual gain from a lively room.
    pub int: u32,
    pub plumpness: u32,
    pub types: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct CareTable {
    pub type_points: f32,
    pub night_points: f32,
    pub morning_points: f32,
    pub warm: CareEffect,
    pub feed: CareEffect,
    pub snack: CareEffect,
    pub toilet: CareEffect,
    pub bath: CareEffect,
    pub play: CareEffect,
}

impl CareTable {
    pub fn effect(&self, kind: CareKind) -> &CareEffect {
        match kind {
            CareKind::Warm => &self.warm,
            CareKind::Feed => &self.feed,
            CareKind::Snack => &self.snack,
            CareKind::Toilet => &self.toilet,
            CareKind::Bath => &self.bath,
            CareKind::Play => &self.play,
        }
    }
}

pub fn care_table() -> &'static CareTable {
    static TABLE: OnceLock<CareTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../data/care.toml")).expect("data/care.toml is valid")
    })
}
