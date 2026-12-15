use nosmon_art::{Build, Element, Lineage};
use nosmon_core::evolution::{adult_form, neck_hint, ostrich_eligible, ostrich_roll};
use nosmon_core::monster::{CareKind, StageLog};
use nosmon_core::stats::Stats;

fn log(play: u32, feed: u32) -> StageLog {
    let mut l = StageLog::default();
    l.cares.insert(CareKind::Play, play);
    l.cares.insert(CareKind::Feed, feed);
    l.speaker_sum = 2 * (play + feed);
    l.wellbeing_sum = 70.0;
    l.wellbeing_hours = 1.0;
    l
}

const FAST: Stats = Stats {
    hp: 10,
    int: 8,
    spd: 20,
};

#[test]
fn becomes_ostrich_when_all_conditions_and_roll_hit() {
    let l = log(5, 5);
    assert!(ostrich_eligible(&l, &FAST, Element::Wind));
    assert_eq!(
        adult_form(&l, &FAST, Element::Wind, 0),
        (Lineage::Ostrich, Build::Nimble)
    );
    assert_eq!(
        adult_form(&l, &FAST, Element::Wind, 69),
        (Lineage::Ostrich, Build::Nimble)
    );
}

#[test]
fn eligible_but_roll_misses_gives_nimble_standard() {
    let l = log(5, 5);
    assert_eq!(
        adult_form(&l, &FAST, Element::Grass, 70),
        (Lineage::Standard, Build::Nimble)
    );
}

#[test]
fn not_ostrich_when_play_share_low() {
    let l = log(3, 7);
    assert!(!ostrich_eligible(&l, &FAST, Element::Wind));
    assert_eq!(adult_form(&l, &FAST, Element::Wind, 0).0, Lineage::Standard);
}

#[test]
fn not_ostrich_when_spd_not_highest() {
    let l = log(8, 2);
    let s = Stats {
        hp: 20,
        int: 8,
        spd: 20,
    };
    assert!(!ostrich_eligible(&l, &s, Element::Wind));
}

#[test]
fn not_ostrich_for_flying_or_robo() {
    let l = log(8, 2);
    assert!(!ostrich_eligible(&l, &FAST, Element::Flying));
    assert!(!ostrich_eligible(&l, &FAST, Element::Robo));
    assert!(!neck_hint(&l, &FAST, Element::Flying));
}

#[test]
fn neck_hint_shows_near_conditions() {
    assert!(neck_hint(&log(3, 7), &FAST, Element::Water));
    assert!(!neck_hint(&log(2, 8), &FAST, Element::Water));
}

#[test]
fn roll_is_deterministic_and_spread() {
    assert_eq!(ostrich_roll("m", 1), ostrich_roll("m", 1));
    let hits = (0..1000)
        .filter(|i| ostrich_roll(&format!("m{i}"), 9) < 70)
        .count();
    assert!((600..800).contains(&hits), "{hits}");
}
