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

/// Profile text (kind 0 `about`) for the monster as it is now.
pub fn profile_about(m: &Monster, doctor: &str) -> String {
    let name = &m.name;
    let look = match m.stage {
        Stage::Egg => "まだたまごの".to_owned(),
        Stage::Larva => {
            let branch = match m.branch {
                Some(Branch::Lively) => "にぎやか系の",
                Some(Branch::Mellow) => "まったり系の",
                None => "",
            };
            format!("{branch}こども（幼体）の")
        }
        Stage::Adult if m.lineage == Lineage::Ostrich => {
            "首の長いダチョウみたいなおとなの".to_owned()
        }
        Stage::Adult => match m.build {
            Some(b) => format!("{}なおとなの", build_ja(b)),
            None => "おとなの".to_owned(),
        },
        Stage::Elder if m.venerable => "部屋の長老の".to_owned(),
        Stage::Elder => "落ちついた".to_owned(),
    };
    let kind = match m.types.primary {
        Some(e) if m.stage != Stage::Egg => {
            format!("（{}タイプ）", element_name(Lang::Ja, e))
        }
        _ => String::new(),
    };
    format!("{doctor}の研究所から来た、{look}のすもん「{name}」{kind}。チャットの部屋でみんなに育てられているよ")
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
            "わしに話しかけて、こう言っておくれ：たねまき（のすもんのたまごを置く）／なづけ <名前>（名前を出す）／ずかん（みんなの図鑑。「ずかん へや」でこの部屋の、「ずかん わたし」でおぬしの図鑑。番号や名前を付けると詳しく）／ヘルプ".into(),
            "Doctor: seed / name <name> / dex [room | me | <number or name>] / help".into(),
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
            let plays = crate::play::plays();
            let ja_plays: Vec<&str> = plays.iter().map(|p| p.ja.as_str()).collect();
            // The first ASCII word of each play is what an English speaker types.
            let en_plays: Vec<&str> = plays
                .iter()
                .filter_map(|p| p.words.iter().find(|w| w.is_ascii()).map(String::as_str))
                .collect();
            t(
                lang,
                format!("このことばで話しかけてね：ごはん（「ごはん りんご」みたいに食べ物も言える）／おやつ／トイレ／おふろ／あそぶ（「あそぶ どろあそび」みたいに遊びも言える）／ステータス{extra_ja}\nあそび：{}", ja_plays.join("、")),
                format!("Commands: feed [food] / snack / toilet / bath / play [game] / status{extra_en}\nGames: {}", en_plays.join(", ")),
            )
        }
    }
}

pub fn status_text(lang: Lang, m: &Monster) -> String {
    let s = m.status.rounded();
    let stage = crate::text::stage_key(m);
    if m.stage == Stage::Egg {
        let need = crate::tick::egg_time(m.warm_count, m.stage_log.warmers.len());
        let left = need.saturating_sub(m.times.stage_elapsed);
        let (h, min) = (left / 3600, left % 3600 / 60);
        return t(
            lang,
            format!(
                "{}（{stage}）\nぬくもり {}\nかえるまで あと{h}時間{min}分くらい（あたためる回数と、あたためた人数で早まるよ）",
                m.name, s.warmth
            ),
            format!(
                "{} ({stage})\nwarmth {}\nhatches in about {h}h {min}m",
                m.name, s.warmth
            ),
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

/// Percent chance that an adult says something more after a care.
pub const CHATTER_PERCENT: u64 = 20;

/// Whether an adult chats after a care. `roll` is any random u64 from the
/// caller; true 20% of the time, never before adulthood.
pub fn adult_chatter(m: &Monster, roll: u64) -> bool {
    m.stage == Stage::Adult && roll % 100 < CHATTER_PERCENT
}
