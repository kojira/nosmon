use nosmon_art::Element;
use nosmon_core::clock::{FakeClock, DAY, HOUR};
use nosmon_core::food::lookup_food;
use nosmon_core::topic::{KeywordScorer, TopicLimiter, TopicScorer, TOPIC_CAP_PER_HOUR};
use nosmon_core::types::TypeScores;

#[test]
fn primary_switches_only_past_15_percent() {
    let mut t = TypeScores::default();
    t.add(Element::Grass, 10.0);
    assert_eq!(t.review(), Some(Element::Grass));
    t.add(Element::Water, 11.0);
    assert_eq!(t.review(), None, "10% ahead is not enough");
    assert_eq!(t.types().primary, Element::Grass);
    t.add(Element::Water, 0.6);
    assert_eq!(t.review(), Some(Element::Water), "11.6 ≥ 11.5");
    assert_eq!(t.types().primary, Element::Water);
}

#[test]
fn secondary_needs_60_percent() {
    let mut t = TypeScores::default();
    t.add(Element::Fire, 10.0);
    t.add(Element::Ice, 5.9);
    t.review();
    assert_eq!(t.visible_secondary(), None);
    t.add(Element::Ice, 0.1);
    assert_eq!(t.visible_secondary(), Some(Element::Ice));
}

#[test]
fn half_life_is_seven_days() {
    let mut t = TypeScores::default();
    t.add(Element::Dark, 8.0);
    t.decay(7 * DAY);
    assert!((t.get(Element::Dark) - 4.0).abs() < 1e-3);
    t.decay(14 * DAY);
    assert!((t.get(Element::Dark) - 1.0).abs() < 1e-3);
}

#[test]
fn food_table() {
    assert_eq!(lookup_food(Some("サカナ")).types, vec![Element::Water]);
    assert_eq!(
        lookup_food(Some("でんち")).types,
        vec![Element::Thunder, Element::Robo]
    );
    let plain = lookup_food(None);
    assert_eq!(plain.types, vec![Element::Normal]);
    assert!(!plain.unknown);
    let odd = lookup_food(Some("ぷりん"));
    assert!(odd.unknown);
    assert_eq!(odd.types, vec![Element::Normal]);
}

#[test]
fn topic_keywords_and_hourly_cap() {
    let s = KeywordScorer;
    assert!(s
        .score("きょうは雨で海もあれてる")
        .iter()
        .any(|(e, _)| *e == Element::Water));
    assert!(s.score("ぼーっとしてた").is_empty());
    let mut lim = TopicLimiter::default();
    let mut t = TypeScores::default();
    let mut clock = FakeClock::new(1_800_000_000 / HOUR * HOUR);
    assert_eq!(
        lim.apply(&s, "a", "雨", clock.now, &mut t),
        0.0,
        "too short"
    );
    for _ in 0..10 {
        lim.apply(&s, "a", "雨と海と川の話をしよう", clock.now, &mut t);
    }
    assert!((t.get(Element::Water) - TOPIC_CAP_PER_HOUR).abs() < 1e-3);
    lim.apply(&s, "b", "雨と海と川の話をしよう", clock.now, &mut t);
    assert!(t.get(Element::Water) > TOPIC_CAP_PER_HOUR);
    clock.advance(HOUR);
    assert!(lim.apply(&s, "a", "雨と海と川の話をしよう", clock.now, &mut t) > 0.0);
}

struct Counting(std::cell::Cell<u32>);

impl TopicScorer for Counting {
    fn score(&self, _: &str) -> Vec<(Element, f32)> {
        self.0.set(self.0.get() + 1);
        vec![(Element::Fire, 2.0)]
    }
}

#[test]
fn capped_person_is_not_scored_and_old_hours_are_purged() {
    let s = Counting(std::cell::Cell::new(0));
    let mut lim = TopicLimiter::default();
    let mut t = TypeScores::default();
    let now = 1_800_000_000 / HOUR * HOUR;
    for _ in 0..5 {
        lim.apply(&s, "a", "火の話をしよう", now, &mut t);
    }
    assert_eq!(s.0.get(), 2, "scorer skipped once the cap is reached");
    lim.apply(&s, "b", "火の話をしよう", now, &mut t);
    assert_eq!(lim.tracked(), 2);
    lim.purge(now + HOUR);
    assert_eq!(lim.tracked(), 0);
}
