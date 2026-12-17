//! The dex table: every reachable species has an entry, numbers are unique,
//! and "ずかん <words>" picks a view or a species.

use std::collections::BTreeSet;

use nosmon_art::{Build, Genome, Lineage, Stage};
use nosmon_core::dex::{
    dex_ask, dex_by_key, dex_species, month_day, species_form, DexAsk, DexView,
};
use nosmon_core::monster::{Branch, Monster};
use nosmon_core::text::species_key;

/// Every species key the rules can produce. Ostrich adults are always nimble.
fn reachable_keys() -> Vec<String> {
    let mut m = Monster::new_egg("x", "x", Genome::from_seed(1), "r", 0);
    let mut keys = vec![species_key(&m)];
    m.stage = Stage::Larva;
    for b in [Branch::Lively, Branch::Mellow] {
        m.branch = Some(b);
        keys.push(species_key(&m));
    }
    for (stage, venerable) in [
        (Stage::Adult, false),
        (Stage::Elder, false),
        (Stage::Elder, true),
    ] {
        m.stage = stage;
        m.venerable = venerable;
        m.lineage = Lineage::Standard;
        for b in Build::ALL {
            m.build = Some(*b);
            keys.push(species_key(&m));
        }
        m.lineage = Lineage::Ostrich;
        m.build = Some(Build::Nimble);
        keys.push(species_key(&m));
    }
    keys
}

#[test]
fn every_reachable_species_has_one_dex_entry() {
    let keys = reachable_keys();
    assert_eq!(keys.len(), 18);
    let table: BTreeSet<&str> = dex_species().iter().map(|s| s.key.as_str()).collect();
    let want: BTreeSet<&str> = keys.iter().map(String::as_str).collect();
    assert_eq!(table, want);
    assert_eq!(dex_species().len(), 18);
}

#[test]
fn dex_numbers_are_unique_and_follow_growth() {
    let nos: Vec<u32> = dex_species().iter().map(|s| s.no).collect();
    assert_eq!(nos, (1..=18).collect::<Vec<_>>());
    assert_eq!(dex_by_key("egg").unwrap().no, 1);
    assert_eq!(dex_species()[2].number(), "No.003");
    let names: BTreeSet<&str> = dex_species().iter().map(|s| s.ja.as_str()).collect();
    assert_eq!(names.len(), 18, "names are unique");
}

#[test]
fn dex_texts_hide_keys_and_numbers() {
    for s in dex_species() {
        for text in [&s.ja, &s.about, &s.hint] {
            assert!(!text.contains(&s.key), "{}", s.key);
            assert!(!text.chars().any(|c| c.is_ascii_digit()), "{text}");
        }
        assert!(
            s.about.contains("じゃ") || s.about.contains("のう"),
            "{}",
            s.about
        );
    }
}

#[test]
fn species_form_reverses_species_key() {
    for s in dex_species() {
        let f = species_form(&s.key).unwrap();
        let mut m = Monster::new_egg("x", "x", Genome::from_seed(1), "r", 0);
        (m.stage, m.venerable, m.branch) = (f.stage, f.venerable, f.branch);
        (m.lineage, m.build) = (f.lineage, f.build);
        assert_eq!(species_key(&m), s.key);
    }
    assert_eq!(species_form("adult-standard"), None);
    assert_eq!(species_form("larva-none"), None);
}

#[test]
fn dex_words_pick_a_view_or_a_species() {
    assert_eq!(dex_ask(""), DexAsk::View(DexView::All));
    assert_eq!(dex_ask("へや"), DexAsk::View(DexView::Room));
    assert_eq!(dex_ask("Room"), DexAsk::View(DexView::Room));
    assert_eq!(dex_ask("わたし"), DexAsk::View(DexView::Mine));
    assert_eq!(dex_ask("me"), DexAsk::View(DexView::Mine));
    let no3 = &dex_species()[2];
    assert_eq!(dex_ask("3"), DexAsk::Species(no3));
    assert_eq!(dex_ask("003"), DexAsk::Species(no3));
    assert_eq!(dex_ask("No.3"), DexAsk::Species(no3));
    let strong = dex_by_key("adult-standard-sturdy").unwrap();
    assert_eq!(dex_ask("ちからもち"), DexAsk::Species(strong));
    assert_eq!(dex_ask("チカラモチ"), DexAsk::Species(strong));
    assert_eq!(dex_ask("99"), DexAsk::Unknown);
    assert_eq!(dex_ask("ねこ"), DexAsk::Unknown);
}

#[test]
fn month_day_is_local_time() {
    // 2026-12-16 00:00 JST = 2026-12-15 15:00 UTC
    assert_eq!(month_day(1_797_346_800), "12/16");
    assert_eq!(month_day(1_797_346_799), "12/15");
}
