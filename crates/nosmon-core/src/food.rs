//! Food table for "ごはん <food>", loaded from data/foods.toml.

use std::sync::OnceLock;

use nosmon_art::Element;
use serde::Deserialize;

use crate::normalize::fold;
use crate::types::element_from_key;

#[derive(Debug, Deserialize)]
struct FoodFile {
    points: f32,
    food: Vec<FoodRow>,
}

#[derive(Debug, Deserialize)]
struct FoodRow {
    words: Vec<String>,
    types: Vec<String>,
}

/// Result of looking up a food word.
#[derive(Debug, Clone, PartialEq)]
pub struct FoodEffect {
    /// Elements that receive `points` each.
    pub types: Vec<Element>,
    pub points: f32,
    /// True when the word was given but is not in the table.
    pub unknown: bool,
}

fn table() -> &'static FoodFile {
    static TABLE: OnceLock<FoodFile> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../data/foods.toml")).expect("data/foods.toml is valid")
    })
}

/// Looks up `word` (any spelling; folded here). `None` means plain food.
pub fn lookup_food(word: Option<&str>) -> FoodEffect {
    let t = table();
    let normal = FoodEffect {
        types: vec![Element::Normal],
        points: t.points,
        unknown: false,
    };
    let Some(word) = word else {
        return normal;
    };
    let w = fold(word);
    match t.food.iter().find(|row| row.words.iter().any(|x| *x == w)) {
        Some(row) => FoodEffect {
            types: row
                .types
                .iter()
                .filter_map(|k| element_from_key(k))
                .collect(),
            points: t.points,
            unknown: false,
        },
        None => FoodEffect {
            unknown: true,
            ..normal
        },
    }
}
