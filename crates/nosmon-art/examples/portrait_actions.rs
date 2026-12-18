//! Cleans a generated picture into a portrait and writes it doing a few
//! actions, for checking the overlay by eye.
//!
//! cargo run -p nosmon-art --example portrait_actions -- RAW.png OUT_DIR

use nosmon_art::{
    clean_portrait, render_png, render_portrait_action_svg, Action, Food, PlayKind, StatusBars,
};

fn main() {
    let mut args = std::env::args().skip(1);
    let raw = std::fs::read(args.next().expect("RAW.png")).unwrap();
    let dir = std::path::PathBuf::from(args.next().expect("OUT_DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let png = clean_portrait(&raw).unwrap();
    std::fs::write(dir.join("portrait.png"), &png).unwrap();
    let actions = [
        ("feed", Action::Feed(Food::Fish)),
        ("bath", Action::Bath),
        (
            "status",
            Action::Status(StatusBars::Hatched([80, 60, 100, 20, 40])),
        ),
        ("rest", Action::Rest),
        ("play", Action::Play(PlayKind::Ball)),
        ("outing", Action::Outing),
        ("help", Action::Help),
        ("toilet", Action::Toilet),
    ];
    for (name, a) in actions {
        let svg = render_portrait_action_svg(&png, a).unwrap();
        std::fs::write(
            dir.join(format!("{name}.png")),
            render_png(&svg, 512).unwrap(),
        )
        .unwrap();
    }
}
