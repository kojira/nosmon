use nosmon_art::Genome;
use nosmon_bot::db::Db;
use nosmon_bot::entry::Entry;
use nosmon_bot::snapshot::MonsterSnap;
use nosmon_bot::world::World;
use nosmon_core::monster::{CareKind, Monster};
use nosmon_core::runaway::run_away;

const T0: u64 = 1_800_000_000;

fn sample() -> Monster {
    let mut m = Monster::new_egg("m1", "ぽち", Genome::from_seed(3), "room-a", T0);
    m.warm_count = 2;
    m.stage_log.cares.insert(CareKind::Warm, 2);
    m.stage_log.warmers.insert("alice".into());
    m.carers.insert("alice".into(), 2);
    m.types.add(nosmon_art::Element::Fire, 1.5);
    m.types.review();
    m
}

#[test]
fn snapshot_roundtrips_monster() {
    let mut m = sample();
    assert_eq!(MonsterSnap::from_monster(&m).to_monster().unwrap(), m);
    run_away(&mut m, "room-b", T0 + 10);
    let back = MonsterSnap::from_monster(&m).to_monster().unwrap();
    assert_eq!(back, m);
    let json = serde_json::to_string(&MonsterSnap::from_monster(&m)).unwrap();
    let snap: MonsterSnap = serde_json::from_str(&json).unwrap();
    assert_eq!(snap.to_monster().unwrap(), m);
}

#[test]
fn world_rebuilds_from_log() {
    let db = Db::in_memory().unwrap();
    let log = [
        Entry::Seeded {
            room: "room-a".into(),
            by: "bob".into(),
            at: T0,
            deadline: T0 + 100,
        },
        Entry::NameSubmitted {
            room: "room-a".into(),
            pubkey: "alice".into(),
            name: "ぽち".into(),
            at: T0 + 1,
        },
        Entry::Born {
            room: "room-a".into(),
            r: "00".repeat(32),
            index: 0,
            snap: MonsterSnap::from_monster(&sample()),
        },
        Entry::Stopped {
            room: "room-z".into(),
            by: "carol".into(),
        },
    ];
    for e in &log {
        db.append(T0, e).unwrap();
    }
    let w = World::replay(&db.entries().unwrap());
    assert!(w.seedings.is_empty());
    assert_eq!(w.monsters["m1"].monster, sample());
    assert!(w.resident_of("room-a").is_some());
    assert!(w.stopped.contains("room-z"));
}

#[test]
fn speech_keeps_no_text_and_dedups_ids() {
    let db = Db::in_memory().unwrap();
    db.record_speech("r", "alice", T0, "[]").unwrap();
    db.record_speech("r", "bob", T0 + 5, "[[\"fire\",1.0]]")
        .unwrap();
    assert_eq!(db.recent_speech("r", T0).unwrap().len(), 2);
    assert_eq!(db.speech_count("r", "alice", T0).unwrap(), 1);
    assert_eq!(db.last_speech_at("r").unwrap(), Some(T0 + 5));
    assert!(db.mark_seen("ev1", T0).unwrap());
    assert!(!db.mark_seen("ev1", T0).unwrap());
    db.note_account("alice", T0 + 50).unwrap();
    db.note_account("alice", T0).unwrap();
    assert_eq!(db.first_seen("alice").unwrap(), Some(T0));
}

#[test]
fn care_entries_without_food_or_play_still_load() {
    let old = r#"{"type":"care","monster":"m1","room":"r","pubkey":"a","command":"play","at":5,"before":[1,2,3,4,5,6],"after":[1,2,3,4,5,6]}"#;
    let e: Entry = serde_json::from_str(old).unwrap();
    assert!(matches!(
        e,
        Entry::Care {
            food: None,
            play: None,
            ..
        }
    ));
    let new = Entry::Care {
        monster: "m1".into(),
        room: "r".into(),
        pubkey: "a".into(),
        command: "play".into(),
        at: 5,
        before: [0; 6],
        after: [0; 6],
        food: None,
        play: Some("mud".into()),
    };
    let json = serde_json::to_string(&new).unwrap();
    assert!(json.contains(r#""play":"mud""#) && !json.contains("food"));
    assert_eq!(serde_json::from_str::<Entry>(&json).unwrap(), new);
}
