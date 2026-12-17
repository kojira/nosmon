//! Parsing chat text addressed to the doctor or to a nosmon.

use serde::Serialize;

use crate::normalize::{fold, is_mention, nfkc, strip_prefix};

/// Commands for the doctor bot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum DoctorCommand {
    Seed,
    /// Name candidate, NFKC-normalised but otherwise as written.
    Name(String),
    Help,
    /// "ずかん" with the words after it, NFKC-normalised (see
    /// [`crate::dex::dex_ask`]).
    Dex(String),
    Stop,
    /// Close naming now instead of waiting for the deadline.
    Close,
    Unknown(String),
}

/// Commands for a nosmon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum MonsterCommand {
    Warm,
    /// Optional food word, folded (hiragana, lowercase).
    Feed(Option<String>),
    Snack,
    Toilet,
    Bath,
    /// Optional play word, folded (hiragana, lowercase).
    Play(Option<String>),
    Status,
    Pickup,
    SendHome,
    Unknown(String),
}

const SEED: &[&str] = &["たねまき", "seed"];
const NAME: &[&str] = &["なづけ", "なまえ", "name"];
const HELP: &[&str] = &["へるぷ", "help", "?"];
const DEX: &[&str] = &["ずかん", "dex"];
const STOP: &[&str] = &["とめて", "stop"];
const CLOSE: &[&str] = &["しめきり", "きめて", "close"];

const WARM: &[&str] = &["あたためる", "あっためる", "warm"];
const FEED: &[&str] = &["ごはん", "えさ", "feed", "food"];
const SNACK: &[&str] = &["おやつ", "snack"];
const TOILET: &[&str] = &["といれ", "toilet"];
const BATH: &[&str] = &["おふろ", "ふろ", "bath"];
const PLAY: &[&str] = &["あそぶ", "あそぼ", "play"];
const STATUS: &[&str] = &["すてーたす", "status", "stats"];
const PICKUP: &[&str] = &["おむかえ", "pickup"];
const SENDHOME: &[&str] = &["おかえり", "sendhome"];

/// Splits the message into (command word, raw argument words), skipping
/// mention tokens. Returns `None` when nothing but mentions is present.
fn split(text: &str) -> Option<(String, Vec<String>)> {
    let normal = nfkc(text);
    let mut words = normal.split_whitespace().filter(|w| !is_mention(w));
    let head = strip_prefix(words.next()?);
    if head.is_empty() {
        return None;
    }
    Some((fold(head), words.map(str::to_owned).collect()))
}

pub fn parse_doctor(text: &str) -> DoctorCommand {
    let Some((word, args)) = split(text) else {
        return DoctorCommand::Unknown(String::new());
    };
    let w = word.as_str();
    if SEED.contains(&w) {
        DoctorCommand::Seed
    } else if NAME.contains(&w) {
        DoctorCommand::Name(args.join(" "))
    } else if HELP.contains(&w) {
        DoctorCommand::Help
    } else if DEX.contains(&w) {
        DoctorCommand::Dex(args.join(" "))
    } else if STOP.contains(&w) {
        DoctorCommand::Stop
    } else if CLOSE.contains(&w) {
        DoctorCommand::Close
    } else {
        DoctorCommand::Unknown(word)
    }
}

pub fn parse_monster(text: &str) -> MonsterCommand {
    let Some((word, args)) = split(text) else {
        return MonsterCommand::Unknown(String::new());
    };
    let w = word.as_str();
    let table: &[(&[&str], MonsterCommand)] = &[
        (WARM, MonsterCommand::Warm),
        (SNACK, MonsterCommand::Snack),
        (TOILET, MonsterCommand::Toilet),
        (BATH, MonsterCommand::Bath),
        (STATUS, MonsterCommand::Status),
        (PICKUP, MonsterCommand::Pickup),
        (SENDHOME, MonsterCommand::SendHome),
    ];
    if FEED.contains(&w) {
        return MonsterCommand::Feed(args.first().map(|a| fold(a)));
    }
    if PLAY.contains(&w) {
        return MonsterCommand::Play(args.first().map(|a| fold(a)));
    }
    table
        .iter()
        .find(|(aliases, _)| aliases.contains(&w))
        .map(|(_, c)| c.clone())
        .unwrap_or(MonsterCommand::Unknown(word))
}

/// A message that is nothing but a care word ("あたためる", "ごはん りんご"),
/// for rooms where people talk without mentioning the nosmon.
/// Only feed and play take one extra word; anything longer is ordinary chat.
pub fn bare_monster(text: &str) -> Option<MonsterCommand> {
    // Care words are short; skip normalising long chat.
    if text.len() > 200 {
        return None;
    }
    let (_, args) = split(text)?;
    let cmd = parse_monster(text);
    let ok = match cmd {
        MonsterCommand::Unknown(_) => false,
        MonsterCommand::Feed(_) | MonsterCommand::Play(_) => args.len() <= 1,
        _ => args.is_empty(),
    };
    ok.then_some(cmd)
}
