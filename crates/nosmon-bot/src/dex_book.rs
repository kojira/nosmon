//! What the dex knows, rebuilt from the log: the first find of each species
//! (everyone's dex) and every time a monster reached a species (the room and
//! personal dex). Older logs lack `SpeciesReached` and the finder in `Dex`;
//! replay infers them from the state snapshots, and an explicit entry always
//! wins over an inferred one.

use std::collections::BTreeMap;

use nosmon_core::dex::DexView;
use nosmon_core::monster::Monster;
use nosmon_core::text::species_key;

/// One monster reaching one species.
#[derive(Debug, Clone, PartialEq)]
pub struct Reach {
    pub monster: Option<String>,
    /// Its home then.
    pub room: Option<String>,
    pub at: u64,
    /// Everyone who had cared for it by then (pubkey hex).
    pub carers: Vec<String>,
    /// How it looked right after becoming the species.
    pub look: Option<Monster>,
    /// Filled from state snapshots, not from an explicit entry.
    pub inferred: bool,
}

impl Reach {
    fn of(m: &Monster, at: u64, inferred: bool) -> Self {
        Reach {
            monster: Some(m.id.clone()),
            room: Some(m.home.clone()),
            at,
            carers: m.carers.keys().cloned().collect(),
            look: Some(m.clone()),
            inferred,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct DexBook {
    /// Species key → its first find.
    pub first: BTreeMap<String, Reach>,
    /// (species key, monster id) → that reach.
    pub reaches: BTreeMap<(String, String), Reach>,
}

impl DexBook {
    pub fn contains(&self, species: &str) -> bool {
        self.first.contains_key(species)
    }

    /// `m` (already in its new form) was seen after `old`; a species change
    /// is a reach (from the state snapshot of an older log, or before the
    /// explicit entries of a newer one).
    pub fn infer(&mut self, old: Option<&Monster>, m: &Monster) {
        let species = species_key(m);
        if old.is_some_and(|o| species_key(o) == species) {
            return;
        }
        let at = m.times.last_tick_at;
        let reach = Reach::of(m, at, true);
        self.reaches
            .entry((species.clone(), m.id.clone()))
            .or_insert_with(|| reach.clone());
        match self.first.get_mut(&species) {
            None => {
                self.first.insert(species, reach);
            }
            // an older `Dex` entry without its finder
            Some(f) if f.monster.is_none() => {
                (f.monster, f.room, f.look) = (reach.monster, reach.room, reach.look);
            }
            Some(_) => {}
        }
    }

    /// An explicit `SpeciesReached`; `m` is the monster's state now.
    pub fn reached(&mut self, species: &str, m: Option<&Monster>, r: Reach) {
        let look = m.filter(|m| species_key(m) == species).cloned();
        let key = (species.to_owned(), r.monster.clone().unwrap_or_default());
        self.reaches.insert(key, Reach { look, ..r });
    }

    /// An explicit `Dex` entry; `m` is the finder's state now.
    pub fn found(&mut self, species: &str, at: u64, m: Option<&Monster>, finder: Reach) {
        if self.first.get(species).is_some_and(|f| !f.inferred) {
            return;
        }
        let look = m.filter(|m| species_key(m) == species).cloned();
        let prev = self.first.remove(species);
        let mut f = Reach {
            at,
            look,
            inferred: false,
            ..finder
        };
        // an older entry without its finder keeps the inferred one
        if f.monster.is_none() {
            if let Some(p) = prev {
                (f.monster, f.room, f.look) = (p.monster, p.room, p.look);
            }
        }
        self.first.insert(species.to_owned(), f);
    }

    /// Found species of a view with their representative (the earliest
    /// reach in it). `room` and `pubkey` pick the room and personal views.
    pub fn view(&self, view: DexView, room: &str, pubkey: &str) -> BTreeMap<String, &Reach> {
        if view == DexView::All {
            return self.first.iter().map(|(k, r)| (k.clone(), r)).collect();
        }
        let mut out: BTreeMap<String, &Reach> = BTreeMap::new();
        for ((species, _), r) in &self.reaches {
            let fits = match view {
                DexView::Room => r.room.as_deref() == Some(room),
                _ => r.carers.iter().any(|c| c == pubkey),
            };
            if !fits {
                continue;
            }
            let earlier = out.get(species).is_none_or(|o| r.at < o.at);
            if earlier {
                out.insert(species.clone(), r);
            }
        }
        out
    }
}

impl crate::world::World {
    /// Applies `Dex`, `SpeciesReached` and `DexPicture`.
    pub(crate) fn apply_dex(&mut self, e: &crate::entry::Entry) {
        use crate::entry::Entry;
        match e {
            Entry::Dex {
                species,
                at,
                monster,
                room,
            } => {
                let m = monster
                    .as_ref()
                    .and_then(|id| self.monsters.get(id))
                    .map(|e| &e.monster);
                let finder = Reach {
                    monster: monster.clone(),
                    room: room.clone(),
                    at: *at,
                    carers: m
                        .map(|m| m.carers.keys().cloned().collect())
                        .unwrap_or_default(),
                    look: None,
                    inferred: false,
                };
                self.dex.found(species, *at, m, finder);
            }
            Entry::SpeciesReached {
                monster,
                room,
                species,
                at,
                carers,
            } => {
                let m = self.monsters.get(monster).map(|e| &e.monster);
                let r = Reach {
                    monster: Some(monster.clone()),
                    room: Some(room.clone()),
                    at: *at,
                    carers: carers.clone(),
                    look: None,
                    inferred: false,
                };
                self.dex.reached(species, m, r);
            }
            Entry::DexPicture { key, sha256, url } => {
                self.dex_pictures
                    .insert(key.clone(), (sha256.clone(), url.clone()));
            }
            _ => {}
        }
    }
}
