//! The nosmon dex (図鑑): one entry per species, loaded from data/dex.toml,
//! and the words that pick a dex view or one species.

use std::sync::OnceLock;

use nosmon_art::{Build, Lineage, Stage};
use serde::Deserialize;

use crate::clock::{Timestamp, DAY, LOCAL_OFFSET_SECS};
use crate::monster::Branch;
use crate::normalize::fold;

#[derive(Debug, Deserialize)]
struct DexFile {
    species: Vec<DexSpecies>,
}

/// One dex entry. `key` is a [`crate::text::species_key`].
#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct DexSpecies {
    pub key: String,
    /// Dex number, 1-based, in growth order.
    pub no: u32,
    pub ja: String,
    pub en: String,
    /// The doctor's description.
    pub about: String,
    /// The doctor's hint while nobody has found it.
    pub hint: String,
}

impl DexSpecies {
    /// "No.003".
    pub fn number(&self) -> String {
        format!("No.{:03}", self.no)
    }

    /// The look of the species, for its silhouette and sample pictures.
    pub fn form(&self) -> SpeciesForm {
        species_form(&self.key).expect("data/dex.toml keys are species keys")
    }
}

/// All species, sorted by number.
pub fn dex_species() -> &'static [DexSpecies] {
    static TABLE: OnceLock<Vec<DexSpecies>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let file: DexFile =
            toml::from_str(include_str!("../data/dex.toml")).expect("data/dex.toml is valid");
        let mut v = file.species;
        v.sort_by_key(|s| s.no);
        v
    })
}

pub fn dex_by_key(key: &str) -> Option<&'static DexSpecies> {
    dex_species().iter().find(|s| s.key == key)
}

/// Stage, venerability, branch, lineage and build that a species key names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeciesForm {
    pub stage: Stage,
    pub venerable: bool,
    pub branch: Option<Branch>,
    pub lineage: Lineage,
    pub build: Option<Build>,
}

/// Inverse of [`crate::text::species_key`]; `None` for an unknown key.
pub fn species_form(key: &str) -> Option<SpeciesForm> {
    let mut form = SpeciesForm {
        stage: Stage::Egg,
        venerable: false,
        branch: None,
        lineage: Lineage::Standard,
        build: None,
    };
    if key == "egg" {
        return Some(form);
    }
    if let Some(b) = key.strip_prefix("larva-") {
        form.stage = Stage::Larva;
        form.branch = Some(match b {
            "lively" => Branch::Lively,
            "mellow" => Branch::Mellow,
            _ => return None,
        });
        return Some(form);
    }
    let mut parts = key.split('-');
    let (stage, venerable) = match parts.next()? {
        "adult" => (Stage::Adult, false),
        "elder" => (Stage::Elder, false),
        "venerable" => (Stage::Elder, true),
        _ => return None,
    };
    form.stage = stage;
    form.venerable = venerable;
    form.lineage = Lineage::parse(parts.next()?)?;
    form.build = Some(Build::parse(parts.next()?)?);
    parts.next().is_none().then_some(form)
}

/// Which collection "ずかん" shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DexView {
    /// Everyone's dex: who found each species first.
    All,
    /// Species reached by monsters whose home is this room.
    Room,
    /// Species reached by monsters the asker cared for, after that care.
    Mine,
}

impl DexView {
    pub fn key(self) -> &'static str {
        match self {
            DexView::All => "all",
            DexView::Room => "room",
            DexView::Mine => "mine",
        }
    }
}

/// What "ずかん <words>" asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DexAsk {
    View(DexView),
    Species(&'static DexSpecies),
    /// A word that names no view and no species.
    Unknown,
}

const ROOM_WORDS: &[&str] = &["へや", "部屋", "room", "here", "ここ"];
const MINE_WORDS: &[&str] = &[
    "わたし",
    "私",
    "me",
    "mine",
    "じぶん",
    "自分",
    "ぼく",
    "おれ",
];

/// Reads the words after "ずかん": none, a view word, a dex number
/// ("3", "003", "No.3") or a species name (Japanese or English).
pub fn dex_ask(words: &str) -> DexAsk {
    let w = fold(words.trim());
    if w.is_empty() {
        return DexAsk::View(DexView::All);
    }
    if ROOM_WORDS.contains(&w.as_str()) {
        return DexAsk::View(DexView::Room);
    }
    if MINE_WORDS.contains(&w.as_str()) {
        return DexAsk::View(DexView::Mine);
    }
    let digits = w.trim_start_matches("no.").trim_start_matches("no");
    let found = match digits.parse::<u32>() {
        Ok(no) => dex_species().iter().find(|s| s.no == no),
        Err(_) => dex_species()
            .iter()
            .find(|s| fold(&s.ja) == w || fold(&s.en) == w),
    };
    found.map_or(DexAsk::Unknown, DexAsk::Species)
}

/// "12/16" in local time (JST), for dex entries.
pub fn month_day(at: Timestamp) -> String {
    // Days since 1970-01-01 → civil date (Howard Hinnant's algorithm).
    let z = ((at + LOCAL_OFFSET_SECS) / DAY) as i64 + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{month}/{day}")
}
