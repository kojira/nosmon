//! Generated portraits as replayed from the log: the newest portrait per
//! monster and stage, the portraits that were given up and the stage news
//! waiting for its portrait.

use std::collections::{BTreeMap, BTreeSet};

use crate::entry::Entry;
use crate::world::World;

/// A generated portrait (see [`Entry::Portrait`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Portrait {
    /// Look key of the drawing it was made from.
    pub look: String,
    pub sha256: String,
    pub url: String,
}

/// Stage news waiting for its portrait (see [`Entry::DebutWaiting`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Debut {
    pub stage: String,
    pub text: String,
}

#[derive(Debug, Default)]
pub struct PortraitBook {
    /// (monster id, stage name) → the newest portrait.
    made: BTreeMap<(String, String), Portrait>,
    /// (monster id, stage name) given up after failures.
    given_up: BTreeSet<(String, String)>,
    /// monster id → its waiting stage news.
    debuts: BTreeMap<String, Debut>,
}

impl PortraitBook {
    /// The portrait of monster `id` at `stage` (a stage name).
    pub fn get(&self, id: &str, stage: &str) -> Option<&Portrait> {
        self.made.get(&(id.to_owned(), stage.to_owned()))
    }

    /// Every newest portrait.
    pub fn all(&self) -> impl Iterator<Item = &Portrait> {
        self.made.values()
    }

    /// True when making this portrait was given up.
    pub fn given_up(&self, id: &str, stage: &str) -> bool {
        self.given_up.contains(&(id.to_owned(), stage.to_owned()))
    }

    /// The stage news of monster `id` waiting for its portrait.
    pub fn debut(&self, id: &str) -> Option<&Debut> {
        self.debuts.get(id)
    }
}

impl World {
    /// Applies `Portrait`, `PortraitGaveUp`, `DebutWaiting` and `DebutShown`.
    pub(crate) fn apply_portrait(&mut self, e: &Entry) {
        match e {
            Entry::Portrait {
                monster,
                stage,
                look,
                sha256,
                url,
            } => {
                let p = Portrait {
                    look: look.clone(),
                    sha256: sha256.clone(),
                    url: url.clone(),
                };
                self.portraits
                    .made
                    .insert((monster.clone(), stage.clone()), p);
            }
            Entry::PortraitGaveUp { monster, stage, .. } => {
                self.portraits
                    .given_up
                    .insert((monster.clone(), stage.clone()));
            }
            Entry::DebutWaiting {
                monster,
                stage,
                text,
            } => {
                let d = Debut {
                    stage: stage.clone(),
                    text: text.clone(),
                };
                self.portraits.debuts.insert(monster.clone(), d);
            }
            Entry::DebutShown { monster, stage }
                if self
                    .portraits
                    .debut(monster)
                    .is_some_and(|d| d.stage == *stage) =>
            {
                self.portraits.debuts.remove(monster);
            }
            _ => {}
        }
    }
}
