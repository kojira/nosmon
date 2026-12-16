//! Announcements, help, status and adult chatter.

use nosmon_art::{Lineage, Stage};

use crate::monster::{Branch, Monster};
use crate::runaway::ReturnReason;
use crate::text::{element_name, t, title_ja, Lang};
use crate::tick::TickEvent;

/// Room announcement for a tick event. `RunawayDue` has no text: the caller
/// announces the move with [`runaway_text`] once the destination is known.
pub fn event_text(lang: Lang, name: &str, ev: &TickEvent) -> Option<String> {
    let s = match ev {
        TickEvent::Hatched { branch } => {
            let (ja, en) = match branch {
                Branch::Lively => ("にぎやか系", "lively"),
                Branch::Mellow => ("まったり系", "mellow"),
            };
            t(
                lang,
                format!("たまごがかえった！ {name}が生まれたよ（{ja}）"),
                format!("The egg hatched! {name} is a {en} larva."),
            )
        }
        TickEvent::BecameAdult {
            lineage: Lineage::Ostrich,
            ..
        } => t(
            lang,
            format!("{name}はおとなになった！ 首の長いダチョウみたいな姿だ！"),
            format!("{name} grew into a long-necked ostrich adult!"),
        ),
        TickEvent::BecameAdult { build, .. } => t(
            lang,
            format!("{name}はおとなになった！（{}）", build_ja(*build)),
            format!("{name} became an adult! ({})", build.name().to_lowercase()),
        ),
        TickEvent::BecameElder { title } => t(
            lang,
            format!(
                "{name}はすっかり落ちついてきた。「{}」と呼ばれているよ",
                title_ja(*title)
            ),
            format!("{name} has become an elder."),
        ),
        TickEvent::Venerable => t(
            lang,
            format!("{name}はこの部屋の長老になった"),
            format!("{name} is now a venerable elder."),
        ),
        TickEvent::NeckHint => t(
            lang,
            format!("{name}…なんだか首が伸びてきた…？"),
            format!("Is {name}'s neck getting longer...?"),
        ),
        TickEvent::TypeChanged { primary } => t(
            lang,
            format!(
                "{name}の体の色がうっすら変わった…{}っぽくなってきた！",
                element_name(lang, *primary)
            ),
            format!(
                "{name}'s colour shifted... it is leaning {} type!",
                element_name(lang, *primary)
            ),
        ),
        TickEvent::LonelyWarning { .. } => t(
            lang,
            format!("{name}はさみしそう…"),
            format!("{name} looks lonely..."),
        ),
        TickEvent::RunawayDue => return None,
        TickEvent::ReturnedHome { reason } => {
            let ja = match reason {
                ReturnReason::Pickup => "おむかえが来て",
                ReturnReason::Natural => "元気になって",
                ReturnReason::SentHome => "見送られて",
            };
            t(
                lang,
                format!("{name}は{ja}おうちに帰ってきた！"),
                format!("{name} came back home!"),
            )
        }
        TickEvent::TakenToLab => t(
            lang,
            format!("{name}は研究所に引き取られた。「おむかえ」でいつでも迎えにいけるよ"),
            format!("{name} was taken in by the lab. Say \"pickup\" there to bring it back."),
        ),
    };
    Some(s)
}

fn build_ja(b: nosmon_art::Build) -> &'static str {
    match b {
        nosmon_art::Build::Sturdy => "がっしり",
        nosmon_art::Build::Nimble => "すばしこい",
        nosmon_art::Build::Clever => "ものしり",
        nosmon_art::Build::Sulky => "いじけ",
    }
}

/// Announcements for a runaway: (home room text, destination room text).
/// `nevent` points at the destination channel.
pub fn runaway_text(lang: Lang, name: &str, nevent: &str) -> (String, String) {
    (
        t(
            lang,
            format!("{name}は家出してしまった… ここにいるみたい：nostr:{nevent}"),
            format!("{name} ran away... now at nostr:{nevent}"),
        ),
        t(
            lang,
            format!("{name}が家出してやってきた。しばらくいっしょにいてあげてね"),
            format!("{name} ran away and is staying here for a while."),
        ),
    )
}

/// Line when a visitor sits next to the room's own monster.
pub fn side_by_side_text(lang: Lang, visitor: &str, resident: &str) -> String {
    t(
        lang,
        format!("{visitor}と{resident}が並んですわっている…"),
        format!("{visitor} and {resident} are sitting side by side..."),
    )
}

/// Commands usable at the current stage (unknown-word reply).
pub fn help_text(lang: Lang, m: Option<&Monster>) -> String {
    match m.map(|m| (m.stage, m.is_away())) {
        None => t(
            lang,
            "わしに話しかけて、こう言っておくれ：たねまき（のすもんのたまごを置く）／なづけ <名前>（名前を出す）／ずかん／ヘルプ".into(),
            "Doctor: seed / name <name> / dex / help".into(),
        ),
        Some((Stage::Egg, _)) => t(
            lang,
            "このことばで話しかけてね：あたためる／ステータス".into(),
            "Commands: warm / status".into(),
        ),
        Some((_, away)) => {
            let extra_ja = if away {
                "／おむかえ／おかえり"
            } else {
                ""
            };
            let extra_en = if away { " / pickup / sendhome" } else { "" };
            t(
                lang,
                format!("このことばで話しかけてね：ごはん（「ごはん りんご」みたいに食べ物も言える）／おやつ／トイレ／おふろ／あそぶ／ステータス{extra_ja}"),
                format!("Commands: feed [food] / snack / toilet / bath / play / status{extra_en}"),
            )
        }
    }
}

pub fn status_text(lang: Lang, m: &Monster) -> String {
    let s = m.status.rounded();
    let stage = crate::text::stage_key(m);
    if m.stage == Stage::Egg {
        return t(
            lang,
            format!("{}（{stage}）\nぬくもり {}", m.name, s.warmth),
            format!("{} ({stage})\nwarmth {}", m.name, s.warmth),
        );
    }
    t(
        lang,
        format!(
            "{}（{stage}）\nおなか {}\nきげん {}\nせいけつ {}\nトイレ {}\nなつき {}\n\nたいりょく {}\nかしこさ {}\nすばやさ {}",
            m.name, s.hunger, s.mood, s.clean, s.toilet, s.bond, m.stats.hp, m.stats.int, m.stats.spd
        ),
        format!(
            "{} ({stage})\nhunger {}\nmood {}\nclean {}\ntoilet {}\nbond {}\n\nhp {}\nint {}\nspd {}",
            m.name, s.hunger, s.mood, s.clean, s.toilet, s.bond, m.stats.hp, m.stats.int, m.stats.spd
        ),
    )
}

const CHATTER_JA: &[&str] = &[
    "ねえねえ、きょうはなにしてたの？",
    "おなかいっぱい…しあわせ",
    "みんなの声がきこえるとうれしいな",
    "ちょっとねむくなってきた",
    "あしたもあそぼうね",
];
const CHATTER_EN: &[&str] = &[
    "Hey, what did you do today?",
    "So full... so happy.",
    "I love hearing everyone talk.",
    "Getting a little sleepy.",
    "Let's play tomorrow too!",
];
/// Percent chance that an adult talks after a care.
pub const CHATTER_PERCENT: u64 = 20;

/// Adult chatter after a care. `roll` is any random u64 from the caller;
/// returns `None` 80% of the time or when not an adult.
pub fn adult_chatter(lang: Lang, m: &Monster, roll: u64) -> Option<&'static str> {
    if m.stage != Stage::Adult || roll % 100 >= CHATTER_PERCENT {
        return None;
    }
    let lines = match lang {
        Lang::Ja => CHATTER_JA,
        Lang::En => CHATTER_EN,
    };
    Some(lines[(roll / 100) as usize % lines.len()])
}
