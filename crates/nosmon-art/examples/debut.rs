//! Writes a debut picture (a portrait on the festive background) for
//! checking by eye.
//!
//! cargo run -p nosmon-art --example debut -- PORTRAIT.png SEED STAGE OUT.png
//! (STAGE: larva, adult or elder)

use nosmon_art::{render_debut_png, Genome, Stage};

fn main() {
    let mut args = std::env::args().skip(1);
    let portrait = std::fs::read(args.next().expect("PORTRAIT.png")).unwrap();
    let seed: u64 = args.next().expect("SEED").parse().unwrap();
    let stage = match args.next().expect("STAGE").as_str() {
        "larva" => Stage::Larva,
        "adult" => Stage::Adult,
        "elder" => Stage::Elder,
        s => panic!("unknown stage {s}"),
    };
    let out = args.next().expect("OUT.png");
    let png = render_debut_png(&portrait, &Genome::from_seed(seed), stage).unwrap();
    std::fs::write(out, png).unwrap();
}
