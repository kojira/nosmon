//! Dex replay: older logs (a `Dex` entry without its finder, no
//! `SpeciesReached`) are filled from state snapshots, and the rebuilt dex
//! equals the live one.

mod common;

use nosmon_art::{Genome, Stage};
use nosmon_bot::entry::Entry;
use nosmon_bot::snapshot::MonsterSnap;
use nosmon_bot::world::World;
use nosmon_core::clock::HOUR;
use nosmon_core::dex::DexView;
use nosmon_core::monster::{Branch, Monster};

use common::kit::Kit;

const T0: u64 = 1_800_000_000;

fn state(m: &Monster) -> Entry {
    Entry::State {
        cause: "tick".into(),
        snap: MonsterSnap::from_monster(m),
    }
}

#[test]
fn old_dex_entries_get_their_finder_from_the_state() {
    let mut m = Monster::new_egg("m1", "ぽち", Genome::from_seed(3), "room-a", T0);
    let born = Entry::Born {
        room: "room-a".into(),
        r: String::new(),
        index: 0,
        snap: MonsterSnap::from_monster(&m),
    };
    m.carers.insert("alice".into(), 1);
    let warmed = state(&m);
    m.stage = Stage::Larva;
    m.branch = Some(Branch::Mellow);
    m.times.last_tick_at = T0 + 48 * HOUR;
    let hatched = state(&m);
    // what an older log wrote: no finder, no SpeciesReached
    let old_dex = serde_json::from_str::<Entry>(&format!(
        r#"{{"type":"dex","species":"larva-mellow","at":{}}}"#,
        T0 + 48 * HOUR
    ))
    .unwrap();
    // older bots logged the find just before the state
    let w = World::replay(&[
        born.clone(),
        warmed.clone(),
        old_dex.clone(),
        hatched.clone(),
    ]);
    let f = &w.dex.first["larva-mellow"];
    assert_eq!(f.monster.as_deref(), Some("m1"));
    assert_eq!(f.at, T0 + 48 * HOUR);
    let w = World::replay(&[born, warmed, hatched, old_dex]);

    let f = &w.dex.first["larva-mellow"];
    assert_eq!(f.monster.as_deref(), Some("m1"));
    assert_eq!(f.room.as_deref(), Some("room-a"));
    assert_eq!(f.at, T0 + 48 * HOUR);
    assert!(!f.inferred, "the explicit entry wins");
    assert_eq!(f.look.as_ref().unwrap().stage, Stage::Larva);
    // the egg had no Dex entry: inferred from the birth
    assert_eq!(w.dex.first["egg"].monster.as_deref(), Some("m1"));
    // room and personal views come from the inferred reaches
    let room = w.dex.view(DexView::Room, "room-a", "");
    assert_eq!(room.len(), 2);
    let mine = w.dex.view(DexView::Mine, "", "alice");
    assert_eq!(mine.keys().collect::<Vec<_>>(), ["larva-mellow"]);
}

#[test]
fn a_dex_entry_without_a_matching_state_stays_without_finder() {
    let old_dex =
        serde_json::from_str::<Entry>(r#"{"type":"dex","species":"adult-standard-sturdy","at":5}"#)
            .unwrap();
    let w = World::replay(&[old_dex]);
    let f = &w.dex.first["adult-standard-sturdy"];
    assert_eq!((f.monster.as_ref(), f.room.as_ref(), f.at), (None, None, 5));
}

#[test]
fn rebuilt_dex_matches_the_live_one() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let mpk = k.monster_pk(&id);
    k.tell(&owner, &room, &mpk, "あたためる");
    k.advance(49 * HOUR);
    let entries = k.bot.db.entries().unwrap();
    let reached = entries
        .iter()
        .filter(|e| matches!(e, Entry::SpeciesReached { .. }))
        .count();
    assert_eq!(reached, 2);
    let rebuilt = World::replay(&entries);
    assert_eq!(rebuilt.dex, k.bot.world.dex);
    assert_eq!(rebuilt.dex.first.len(), 2);
}
