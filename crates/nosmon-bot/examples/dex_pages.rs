//! Writes sample dex pages (0, 1, 10 and all species found) and two species
//! cards into the given directory, for checking the layout by eye.
//!
//! cargo run -p nosmon-bot --example dex_pages -- OUT_DIR

use nosmon_art::{Element, Genome};
use nosmon_bot::dex_art::{dex_card_png, dex_page_png};
use nosmon_bot::dex_book::Reach;
use nosmon_core::dex::dex_species;
use nosmon_core::monster::Monster;

/// A monster of species `i` with its own genome and a type.
fn sample(i: usize) -> Reach {
    let s = &dex_species()[i];
    let f = s.form();
    let mut m = Monster::new_egg("x", "x", Genome::from_seed(100 + i as u64), "r", 0);
    (m.stage, m.venerable, m.branch) = (f.stage, f.venerable, f.branch);
    (m.lineage, m.build) = (f.lineage, f.build);
    m.types.add(Element::from_index(i % Element::COUNT), 5.0);
    m.types.review();
    m.status.warmth = 60.0;
    Reach {
        monster: Some("x".into()),
        room: None,
        at: 0,
        carers: Vec::new(),
        look: Some(m),
        inferred: false,
    }
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("OUT_DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let all: Vec<Reach> = (0..dex_species().len()).map(sample).collect();
    let picks: [(&str, Vec<usize>); 4] = [
        ("0", vec![]),
        ("1", vec![0]),
        ("10", vec![0, 1, 2, 3, 4, 6, 7, 8, 10, 13]),
        ("all", (0..all.len()).collect()),
    ];
    for (name, found) in picks {
        let cells: Vec<_> = dex_species()
            .iter()
            .enumerate()
            .map(|(i, s)| (s, found.contains(&i).then(|| &all[i]), None))
            .collect();
        let png = dex_page_png(&cells).unwrap();
        std::fs::write(dir.join(format!("dex-page-{name}.png")), png).unwrap();
    }
    let s = &dex_species()[3];
    std::fs::write(
        dir.join("dex-card-4-found.png"),
        dex_card_png(s, Some(&all[3]), None).unwrap(),
    )
    .unwrap();
    std::fs::write(
        dir.join("dex-card-8-missing.png"),
        dex_card_png(&dex_species()[7], None, None).unwrap(),
    )
    .unwrap();
}
