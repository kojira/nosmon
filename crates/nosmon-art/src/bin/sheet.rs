//! Contact-sheet generator for checking the art direction.
//!
//! cargo run -p nosmon-art --release --bin sheet -- --seed 1 --stage adult --count 100 --out sheet.png
//! Modes: random (default), stages, types, parts, actions, commands, colors.

use std::process::ExitCode;

use nosmon_art::sheet::{self, SheetArgs};

const USAGE: &str =
    "usage: sheet [--mode random|stages|types|parts|actions|commands|colors] [--seed N] [--stage egg|larva|adult|elder]
             [--type ELEMENT] [--build sturdy|nimble|clever|sulky] [--lineage standard|ostrich]
             [--count N] [--cols N]
             [--cell PX] --out FILE.png
  random  COUNT creatures from SEED (stage/type/build random unless given)
  stages  4x5 grid per stage: rows egg, larva, adult, elder
  types   one column per element (12), rows egg/larva/adult/elder
          (ostrich: rows larva hint/adult/elder)
  --lineage ostrich renders adults/elders as the ostrich line and larvae
          with the ostrich hint
  parts   catalogue of eyes, brows, mouths and ears
  actions eating (each food, snack), each play and the bath for a few creatures
  commands warming, toilet, rest, outing, help and status cards
  colors  the SEED creature in every colour set (one column per set),
          rows pale/mid/deep adult, larva, egg";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let parsed = match SheetArgs::parse(&args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match sheet::write(&parsed) {
        Ok(()) => {
            println!("wrote {}", parsed.out);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
