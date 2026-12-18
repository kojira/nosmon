//! Makes real portraits of two seed 7 adults with the configured generator
//! (NOSMON_PORTRAIT_CMD, NOSMON_PORTRAIT_MODEL) and writes the drawing, the
//! portrait and a few pictures with it into OUT_DIR, for checking by eye.
//!
//! cargo run -p nosmon-bot --example portrait_try -- OUT_DIR

use nosmon_art::{Action, Build, Element, Food, Genome, Stage};
use nosmon_bot::art::{render_monster_png, render_shown_action_png};
use nosmon_bot::bot::status_action;
use nosmon_bot::portrait::{CodexMaker, PortraitConfig, PortraitMaker};
use nosmon_core::monster::Monster;

fn adult(build: Build, element: Element) -> Monster {
    let mut m = Monster::new_egg("x", "x", Genome::from_seed(7), "r", 0);
    (m.stage, m.build) = (Stage::Adult, Some(build));
    m.types.add(element, 5.0);
    m.types.review();
    m
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("OUT_DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let config = PortraitConfig::from_env().expect("NOSMON_PORTRAIT_CMD");
    let maker = CodexMaker::new(config);
    for (name, m) in [
        ("seed7-sturdy-fire", adult(Build::Sturdy, Element::Fire)),
        ("seed7-nimble-water", adult(Build::Nimble, Element::Water)),
    ] {
        let drawing = render_monster_png(&m).unwrap();
        std::fs::write(dir.join(format!("{name}-drawing.png")), &drawing).unwrap();
        let start = std::time::Instant::now();
        let portrait = maker.make(&drawing).unwrap();
        println!("{name}: {:?}", start.elapsed());
        std::fs::write(dir.join(format!("{name}-portrait.png")), &portrait).unwrap();
        for (what, a) in [
            ("feed", Action::Feed(Food::Fish)),
            ("bath", Action::Bath),
            ("status", status_action(&m)),
            ("rest", Action::Rest),
        ] {
            let png = render_shown_action_png(&m, Some(&portrait), a).unwrap();
            std::fs::write(dir.join(format!("{name}-{what}.png")), png).unwrap();
        }
    }
}
