//! Play kinds for "あそぶ <play>", loaded from data/plays.toml.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::care_table::CareEffect;
use crate::normalize::fold;

#[derive(Debug, Deserialize)]
struct PlayFile {
    play: Vec<Play>,
}

/// One kind of play: names, the words that pick it, and its effect.
#[derive(Debug, Deserialize)]
pub struct Play {
    /// Stable key for the log and pictures ("mud").
    pub key: String,
    pub ja: String,
    pub en: String,
    /// Folded spellings (hiragana, lowercase).
    pub words: Vec<String>,
    /// Replaces the `[play]` row of care.toml.
    #[serde(flatten)]
    pub effect: CareEffect,
}

/// The play that happens and whether the asked word was unknown.
#[derive(Debug, Clone, Copy)]
pub struct PlayChoice {
    pub play: &'static Play,
    /// A word was given but names no play; `play` was picked at random.
    pub unknown: bool,
}

pub fn plays() -> &'static [Play] {
    static TABLE: OnceLock<PlayFile> = OnceLock::new();
    &TABLE
        .get_or_init(|| {
            toml::from_str(include_str!("../data/plays.toml")).expect("data/plays.toml is valid")
        })
        .play
}

pub fn play_by_key(key: &str) -> Option<&'static Play> {
    plays().iter().find(|p| p.key == key)
}

/// The play named by `word` (any spelling), or one picked by `roll` when no
/// word or an unknown word is given. The same roll always picks the same play.
pub fn choose_play(word: Option<&str>, roll: u64) -> PlayChoice {
    let all = plays();
    let random = &all[(roll % all.len() as u64) as usize];
    let Some(word) = word else {
        return PlayChoice {
            play: random,
            unknown: false,
        };
    };
    let w = fold(word);
    match all.iter().find(|p| p.words.contains(&w)) {
        Some(play) => PlayChoice {
            play,
            unknown: false,
        },
        None => PlayChoice {
            play: random,
            unknown: true,
        },
    }
}
