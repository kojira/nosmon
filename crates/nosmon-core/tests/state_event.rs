mod common;

use common::*;
use nosmon_art::Element;
use nosmon_core::clock::{FakeClock, HOUR};
use nosmon_core::event::state_content;
use nosmon_core::monster::CareKind;
use nosmon_core::room::Liveliness;
use nosmon_core::text::{care_text, Lang};
use nosmon_core::text_events::{adult_chatter, help_text};

#[test]
fn content_json_has_section9_fields_plus_genome_and_types() {
    let mut clock = FakeClock::new(T0);
    let mut m = egg(&clock);
    run_hours(&mut m, &mut clock, 48);
    let out = do_care(
        &mut m,
        "alice",
        CareKind::Feed,
        Some("さかな"),
        clock.now,
        3,
    )
    .unwrap();
    let text = care_text(Lang::Ja, &m.name, &out, clock.now);
    assert!(text.starts_with("ぽちはごはんを食べた！ おなか"), "{text}");
    assert!(!text.contains("次のお世話"), "{text}");
    m.types.review();
    let live = Liveliness {
        speakers: 3,
        messages: 4,
    };
    let c = state_content(&m, live, "https://blossom.example/x.png", clock.now);
    let v: serde_json::Value = serde_json::from_str(&c.to_json()).unwrap();
    for key in [
        "v",
        "name",
        "stage",
        "species",
        "picture",
        "home",
        "location",
        "stats",
        "status",
        "next_care_at",
        "room_ok",
        "top_carers",
        "updated_at",
        "genome",
        "types",
    ] {
        assert!(v.get(key).is_some(), "missing {key}");
    }
    assert_eq!(v["stage"], "larva");
    assert_eq!(v["species"], "larva-mellow");
    assert!(v["status"]["warmth"].is_u64());
    assert_eq!(v["room_ok"]["needed"], 2);
    assert_eq!(v["top_carers"][0]["pubkey"], "alice");
    assert_eq!(v["types"]["primary"], "water");
    // one care of three: the next may come now
    assert_eq!(v["next_care_at"], clock.now);
    assert_eq!(v["genome"]["lineage"], "Standard");
}

#[test]
fn night_and_morning_care_add_dark_and_light() {
    // T0 + 48h is 08:00 UTC = 17:00 JST; +5h = 22:00 JST, +8h more = 06:00 JST.
    let mut clock = FakeClock::new(T0);
    let mut m = egg(&clock);
    run_hours(&mut m, &mut clock, 48);
    clock.advance(5 * HOUR);
    do_care(&mut m, "a", CareKind::Play, None, clock.now, 2).unwrap();
    assert!(m.types.get(Element::Dark) > 0.0);
    clock.advance(8 * HOUR);
    do_care(&mut m, "b", CareKind::Bath, None, clock.now, 2).unwrap();
    assert!(m.types.get(Element::Light) > 0.0);
    assert!(m.types.get(Element::Water) > 0.0);
    assert!(m.types.get(Element::Wind) > 0.0);
}

#[test]
fn help_and_chatter() {
    let clock = FakeClock::new(T0);
    let m = egg(&clock);
    assert!(help_text(Lang::Ja, Some(&m)).contains("あたためる"));
    assert!(help_text(Lang::En, None).contains("seed"));
    assert!(!adult_chatter(&m, 0));
}

#[test]
fn nosmon_words_are_quoted_and_eggs_say_nothing() {
    use nosmon_art::{Element, Stage};
    use nosmon_core::monster::CareKind;
    use nosmon_core::voice::{care_line, chatter_line};
    let clock = FakeClock::new(T0);
    let mut m = egg(&clock);
    assert!(care_line(&m, CareKind::Warm, 0).unwrap().starts_with("「…"));
    m.stage = Stage::Larva;
    let cry = care_line(&m, CareKind::Feed, 1).unwrap();
    assert!(cry.starts_with('「') && cry.ends_with('」'), "{cry}");
    m.stage = Stage::Adult;
    let plain = care_line(&m, CareKind::Feed, 0).unwrap();
    assert!(plain.contains("にゃ"), "{plain}");
    m.types.primary = Some(Element::Fire);
    let fire = care_line(&m, CareKind::Feed, 0).unwrap();
    assert!(fire.contains("ぜ"), "{fire}");
    assert!(chatter_line(&m, 5).starts_with('「'));
    assert!(nosmon_core::voice::rest_line(&m, 0).contains("ぜ"));
}
