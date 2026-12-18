//! Generated portraits as replayed from the log: the newest portrait per
//! monster and stage, and the portraits that were given up.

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

#[derive(Debug, Default)]
pub struct PortraitBook {
    /// (monster id, stage name) → the newest portrait.
    made: BTreeMap<(String, String), Portrait>,
    /// (monster id, stage name) given up after failures.
    given_up: BTreeSet<(String, String)>,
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
}

impl World {
    /// Applies `Portrait` and `PortraitGaveUp`.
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
            _ => {}
        }
    }
}
