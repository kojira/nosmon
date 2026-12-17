mod common;

use common::*;
use nosmon_art::Stage;
use nosmon_core::care::{care, CareOutcome, CareRequest};
use nosmon_core::care_table::care_table;
use nosmon_core::clock::FakeClock;
use nosmon_core::command::{bare_monster, MonsterCommand};
use nosmon_core::monster::{CareKind, Monster};
use nosmon_core::play::{choose_play, plays};
use nosmon_core::text::{care_text, Lang};
use nosmon_core::text_events::help_text;

fn larva(clock: &mut FakeClock) -> Monster {
    let mut m = egg(clock);
    run_hours(&mut m, clock, 48);
    assert_eq!(m.stage, Stage::Larva);
    m
}

fn play(m: &mut Monster, word: Option<&str>, roll: u64, now: u64) -> CareOutcome {
    m.status.clean = 80.0;
    let room = lively_room(now, 2);
    let req = CareRequest {
        pubkey: "a",
        kind: CareKind::Play,
        food: None,
        play: word,
        roll,
        sent_at: now,
        now,
    };
    care(m, &room, &req, &everyone).unwrap()
}

#[test]
fn at_least_six_plays_with_unique_words() {
    let all = plays();
    assert!(all.len() >= 6);
    let mut words: Vec<&str> = all
        .iter()
        .flat_map(|p| p.words.iter())
        .map(|w| w.as_str())
        .collect();
    let n = words.len();
    words.sort();
    words.dedup();
    assert_eq!(words.len(), n, "a word names one play only");
    for p in all {
        assert!(
            p.words.iter().any(|w| w.is_ascii()),
            "{} has an English word",
            p.key
        );
        assert!(p
            .words
            .iter()
            .all(|w| *w == nosmon_core::normalize::fold(w)));
    }
}

#[test]
fn named_play_is_done() {
    let mut clock = FakeClock::new(T0);
    let mut m = larva(&mut clock);
    let o = play(&mut m, Some("ドロアソビ"), 0, clock.now);
    assert_eq!(o.play, Some("mud"));
    assert!(!o.unknown_play);
    let text = care_text(Lang::Ja, "ぽち", &o, clock.now);
    assert!(text.contains("どろあそびであそんだ"), "{text}");
    assert!(text.contains("せいけつ 80→55"), "{text}");
    assert_eq!(choose_play(Some("mud"), 3).play.key, "mud");
    assert_eq!(choose_play(Some("Kite"), 3).play.key, "kite");
}

#[test]
fn plain_play_is_random_but_repeatable() {
    let mut seen = std::collections::BTreeSet::new();
    for roll in 0..60u64 {
        let a = choose_play(None, roll);
        assert!(!a.unknown);
        assert_eq!(a.play.key, choose_play(None, roll).play.key);
        seen.insert(a.play.key.as_str());
    }
    assert_eq!(seen.len(), plays().len(), "every play comes up");
}

#[test]
fn unknown_play_word_is_random_and_said() {
    let mut clock = FakeClock::new(T0);
    let mut m = larva(&mut clock);
    let c = choose_play(Some("すもう"), 4);
    assert!(c.unknown);
    assert_eq!(c.play.key, choose_play(None, 4).play.key);
    let o = play(&mut m, Some("すもう"), 4, clock.now);
    assert!(o.unknown_play);
    let text = care_text(Lang::Ja, "ぽち", &o, clock.now);
    let first = text.lines().next().unwrap();
    assert!(first.contains("知らない"), "{text}");
    assert!(first.contains(&c.play.ja), "{text}");
}

#[test]
fn play_effects_follow_the_kind() {
    let mut clock = FakeClock::new(T0);
    let base = larva(&mut clock);
    let mut a = base.clone();
    let mut b = base.clone();
    play(&mut a, Some("かくれんぼ"), 0, clock.now);
    play(&mut b, Some("みずあそび"), 0, clock.now);
    assert_eq!(a.stats.int, b.stats.int + 1, "hide-and-seek adds int");
    let mut c = base.clone();
    play(&mut c, Some("おいかけっこ"), 0, clock.now);
    assert!(c.stats.spd >= base.stats.spd + 3);
    assert!(c.types.get(nosmon_art::Element::Wind) > base.types.get(nosmon_art::Element::Wind));
}

#[test]
fn every_play_dirties_more_than_eating() {
    let t = care_table();
    assert!(t.feed.clean < 0.0 && t.snack.clean < 0.0);
    let eat = t.feed.clean.min(t.snack.clean);
    for p in plays() {
        assert!(p.effect.clean < eat, "{}", p.key);
        assert!((-25.0..=-10.0).contains(&p.effect.clean), "{}", p.key);
    }
    let dirtiest = plays().iter().map(|p| p.effect.clean).fold(0.0, f32::min);
    assert_eq!(dirtiest, -25.0);
}

#[test]
fn eating_lowers_clean() {
    let mut clock = FakeClock::new(T0);
    let mut m = larva(&mut clock);
    m.status.clean = 50.0;
    let o = do_care(&mut m, "a", CareKind::Feed, Some("さかな"), clock.now, 2).unwrap();
    assert_eq!((o.before.clean, o.after.clean), (50, 45));
    assert_eq!(o.food, Some("fish"));
    assert!(care_text(Lang::Ja, "ぽち", &o, clock.now).contains("せいけつ 50→45"));
    clock.advance(11 * 60);
    let o = do_care(&mut m, "b", CareKind::Snack, None, clock.now, 2).unwrap();
    assert_eq!((o.before.clean, o.after.clean), (45, 40));
    assert_eq!(o.food, None);
}

#[test]
fn bare_play_word_takes_one_argument() {
    assert_eq!(
        bare_monster("あそぶ どろあそび"),
        Some(MonsterCommand::Play(Some("どろあそび".into())))
    );
    assert_eq!(bare_monster("あそぶ"), Some(MonsterCommand::Play(None)));
    assert_eq!(bare_monster("あそぶ どろ あそび"), None);
}

#[test]
fn help_lists_the_plays() {
    let mut clock = FakeClock::new(T0);
    let m = larva(&mut clock);
    let ja = help_text(Lang::Ja, Some(&m));
    assert!(ja.contains("「あそぶ どろあそび」"), "{ja}");
    for p in plays() {
        assert!(ja.contains(&p.ja), "{ja}");
    }
}
