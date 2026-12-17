//! Bot reply templates in Japanese and English.

use nosmon_art::{Build, Lineage, Stage};

use crate::care::{CareOutcome, Refusal};
use crate::monster::{Branch, CareKind, Monster};
use crate::play::play_by_key;
use crate::stats::StatKind;
use crate::types::element_ja;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ja,
    En,
}

/// Picks JA or EN.
pub(crate) fn t(lang: Lang, ja: String, en: String) -> String {
    match lang {
        Lang::Ja => ja,
        Lang::En => en,
    }
}

pub fn stage_key(m: &Monster) -> &'static str {
    match m.stage {
        Stage::Egg => "egg",
        Stage::Larva => "larva",
        Stage::Adult => "adult",
        Stage::Elder if m.venerable => "venerable",
        Stage::Elder => "elder",
    }
}

/// Stable species key, e.g. `larva-lively`, `adult-ostrich-nimble`.
pub fn species_key(m: &Monster) -> String {
    let branch = match m.branch {
        Some(Branch::Lively) => "lively",
        Some(Branch::Mellow) => "mellow",
        None => "none",
    };
    let lineage = match m.lineage {
        Lineage::Standard => "standard",
        Lineage::Ostrich => "ostrich",
    };
    let build = m.build.map_or("none", |b| match b {
        Build::Sturdy => "sturdy",
        Build::Nimble => "nimble",
        Build::Clever => "clever",
        Build::Sulky => "sulky",
    });
    match m.stage {
        Stage::Egg => "egg".to_owned(),
        Stage::Larva => format!("larva-{branch}"),
        _ => format!("{}-{lineage}-{build}", stage_key(m)),
    }
}

pub fn care_name(lang: Lang, k: CareKind) -> &'static str {
    match (lang, k) {
        (Lang::Ja, CareKind::Warm) => "あたためる",
        (Lang::Ja, CareKind::Feed) => "ごはん",
        (Lang::Ja, CareKind::Snack) => "おやつ",
        (Lang::Ja, CareKind::Toilet) => "トイレ",
        (Lang::Ja, CareKind::Bath) => "おふろ",
        (Lang::Ja, CareKind::Play) => "あそぶ",
        (Lang::En, CareKind::Warm) => "warm",
        (Lang::En, CareKind::Feed) => "feed",
        (Lang::En, CareKind::Snack) => "snack",
        (Lang::En, CareKind::Toilet) => "toilet",
        (Lang::En, CareKind::Bath) => "bath",
        (Lang::En, CareKind::Play) => "play",
    }
}

fn minutes(secs: u64) -> u64 {
    secs.div_ceil(60)
}

/// Sentence explaining a refusal.
pub fn refusal_text(lang: Lang, name: &str, r: &Refusal) -> String {
    match *r {
        Refusal::WrongStage { stage: Stage::Egg } => t(
            lang,
            format!("{name}はまだたまごだよ。いまは「あたためる」だけできるよ"),
            format!("{name} is still an egg. Only \"warm\" works now."),
        ),
        Refusal::WrongStage { .. } => t(
            lang,
            format!("{name}はもうたまごじゃないよ"),
            format!("{name} is no longer an egg."),
        ),
        Refusal::RoomCooldown { remaining } => t(
            lang,
            format!(
                "{name}はひと休み中。次のお世話はあと {}分",
                minutes(remaining)
            ),
            format!(
                "{name} is resting. Next care in {} min.",
                minutes(remaining)
            ),
        ),
        Refusal::PersonCooldown { remaining } => t(
            lang,
            format!(
                "さっきお世話したばかりだよ。あなたの次のお世話はあと {}分",
                minutes(remaining)
            ),
            format!(
                "You just cared for {name}. Your next care in {} min.",
                minutes(remaining)
            ),
        ),
        Refusal::SnackLimit => t(
            lang,
            "おやつは1日3回までだよ".to_owned(),
            "Snacks are limited to 3 per day.".to_owned(),
        ),
        Refusal::TooLate => t(
            lang,
            "ごめんね、その声は届くのがおそかったみたい。もう一度言ってね".to_owned(),
            "That message arrived too late to count as care.".to_owned(),
        ),
    }
}

/// "ぽちはごはんを食べた！ おなか 62→85、きげん 70→74。次のお世話はあと 10分"
pub fn care_text(lang: Lang, name: &str, o: &CareOutcome, now: u64) -> String {
    let b = &o.before;
    let a = &o.after;
    let mut parts: Vec<(&str, &str, u8, u8)> = vec![
        ("おなか", "hunger", b.hunger, a.hunger),
        ("きげん", "mood", b.mood, a.mood),
        ("せいけつ", "clean", b.clean, a.clean),
        ("トイレ", "toilet", b.toilet, a.toilet),
        ("ぬくもり", "warmth", b.warmth, a.warmth),
        ("なつき", "bond", b.bond, a.bond),
    ];
    parts.retain(|p| p.2 != p.3);
    let ja_list: Vec<String> = parts
        .iter()
        .map(|p| format!("{} {}→{}", p.0, p.2, p.3))
        .collect();
    let en_list: Vec<String> = parts
        .iter()
        .map(|p| format!("{} {}→{}", p.1, p.2, p.3))
        .collect();
    let wait = minutes(o.next_care_at.saturating_sub(now));
    let play = o.play.and_then(play_by_key);
    let ja_head = match o.kind {
        CareKind::Warm => format!("{name}のたまごをあたためた！"),
        CareKind::Feed => format!("{name}はごはんを食べた！"),
        CareKind::Snack => format!("{name}はおやつを食べた！"),
        CareKind::Toilet => format!("{name}はトイレをすませた！"),
        CareKind::Bath => format!("{name}はおふろに入った…ちょっといやそう"),
        CareKind::Play => match play {
            Some(p) => format!("{name}は{}であそんだ！", p.ja),
            None => format!("{name}はたくさんあそんだ！"),
        },
    };
    let en_head = match play {
        Some(p) => format!("{name}: {}!", p.en),
        None => format!("{name}: {}!", care_name(Lang::En, o.kind)),
    };
    let unknown = if o.unknown_food {
        t(
            lang,
            "（知らない食べ物だったみたい）".into(),
            " (Never heard of that food.)".into(),
        )
    } else {
        String::new()
    };
    let unknown_play = match play.filter(|_| o.unknown_play) {
        Some(p) => t(
            lang,
            format!("それは知らないあそびだから、{}にしたよ\n", p.ja),
            format!("Never heard of that game, so: {}.\n", p.en),
        ),
        None => String::new(),
    };
    t(
        lang,
        format!(
            "{unknown_play}{ja_head}{unknown} {}。次のお世話はあと {wait}分",
            ja_list.join("、")
        ),
        format!(
            "{unknown_play}{en_head}{unknown} {}. Next care in {wait} min.",
            en_list.join(", ")
        ),
    )
}

pub fn title_ja(k: StatKind) -> &'static str {
    match k {
        StatKind::Hp => "ちからもち",
        StatKind::Int => "ものしり",
        StatKind::Spd => "はやあし",
    }
}

pub fn element_name(lang: Lang, e: nosmon_art::Element) -> String {
    match lang {
        Lang::Ja => element_ja(e).to_owned(),
        Lang::En => crate::types::element_key(e).to_owned(),
    }
}
