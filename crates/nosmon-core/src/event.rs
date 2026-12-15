//! Content JSON of the state event (design §9 plus `genome` and `types`).

use serde::Serialize;

use crate::care::next_care_at;
use crate::clock::Timestamp;
use crate::monster::{Location, Monster};
use crate::room::{Liveliness, LIVELY_MIN_MESSAGES, LIVELY_MIN_SPEAKERS};
use crate::stats::{Stats, StatusView};
use crate::text::{species_key, stage_key};
use crate::types::TypesView;

pub const CONTENT_VERSION: u32 = 1;
pub const TOP_CARERS: usize = 5;

#[derive(Debug, Clone, Serialize)]
pub struct StateContent {
    pub v: u32,
    pub name: String,
    pub stage: &'static str,
    pub species: String,
    pub picture: String,
    pub home: String,
    pub location: String,
    pub stats: Stats,
    pub status: StatusView,
    pub next_care_at: Timestamp,
    pub room_ok: RoomOk,
    pub top_carers: Vec<TopCarer>,
    pub updated_at: Timestamp,
    pub genome: GenomeView,
    pub types: TypesView,
}

#[derive(Debug, Clone, Serialize)]
pub struct RoomOk {
    pub speakers: usize,
    pub needed: usize,
    pub messages: usize,
    pub messages_needed: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct TopCarer {
    pub pubkey: String,
    pub count: u32,
}

/// Genes as variant names, so clients can show or re-render them.
#[derive(Debug, Clone, Serialize)]
pub struct GenomeView {
    pub seed: String,
    pub eyes: &'static str,
    pub brows: &'static str,
    pub mouth: &'static str,
    pub ears: &'static str,
    pub cheeks: &'static str,
    pub pattern: &'static str,
    pub hue: u16,
    pub lightness: &'static str,
    pub lineage: &'static str,
}

fn genome_view(m: &Monster) -> GenomeView {
    let g = &m.genome;
    GenomeView {
        seed: format!("{:016x}", g.seed),
        eyes: g.eyes.name(),
        brows: g.brows.name(),
        mouth: g.mouth.name(),
        ears: g.ears.name(),
        cheeks: g.cheeks.name(),
        pattern: g.pattern.name(),
        hue: g.hue,
        lightness: g.lightness.name(),
        lineage: m.lineage.name(),
    }
}

/// Builds the content. `picture` is the uploaded PNG URL.
pub fn state_content(m: &Monster, live: Liveliness, picture: &str, now: Timestamp) -> StateContent {
    StateContent {
        v: CONTENT_VERSION,
        name: m.name.clone(),
        stage: stage_key(m),
        species: species_key(m),
        picture: picture.to_owned(),
        home: m.home.clone(),
        location: match &m.location {
            Location::Home => m.home.clone(),
            Location::Visiting { room, .. } | Location::Lab { room, .. } => room.clone(),
        },
        stats: m.stats,
        status: m.status.rounded(),
        next_care_at: next_care_at(m, now),
        room_ok: RoomOk {
            speakers: live.speakers,
            needed: LIVELY_MIN_SPEAKERS,
            messages: live.messages,
            messages_needed: LIVELY_MIN_MESSAGES,
        },
        top_carers: m
            .top_carers(TOP_CARERS)
            .into_iter()
            .map(|(pubkey, count)| TopCarer { pubkey, count })
            .collect(),
        updated_at: now,
        genome: genome_view(m),
        types: m.types.view(),
    }
}

impl StateContent {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("state content serialises")
    }
}
