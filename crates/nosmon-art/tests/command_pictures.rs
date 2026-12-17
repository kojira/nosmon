//! Warming, toilet, rest, outing, help and status card pictures.

use nosmon_art::sheet_actions::command_actions;
use nosmon_art::{bar_step, body_fit, render_action_svg, render_png, render_svg};
use nosmon_art::{Action, Build, Element, Genome, Lineage, Stage, StatusBars, Types};

#[test]
fn command_keys_round_trip() {
    for egg in [false, true] {
        for a in command_actions(egg) {
            assert_eq!(Action::from_key(&a.key()), Some(a), "{}", a.key());
        }
    }
    let card = Action::Status(StatusBars::Hatched([80, 60, 100, 20, 0]));
    assert_eq!(card.key(), "status:80-60-100-20-0");
    assert_eq!(Action::Status(StatusBars::Egg(40)).key(), "status:egg-40");
    assert_eq!(Action::Warm.key(), "warm");
    for bad in [
        "status:80-60",
        "status:81-60-100-20-0",
        "status:egg-120",
        "status:",
    ] {
        assert_eq!(Action::from_key(bad), None, "{bad}");
    }
}

#[test]
fn status_bars_round_to_steps_of_twenty() {
    assert_eq!(bar_step(0.0), 0);
    assert_eq!(bar_step(9.9), 0);
    assert_eq!(bar_step(10.0), 20);
    assert_eq!(bar_step(49.0), 40);
    assert_eq!(bar_step(50.0), 60);
    assert_eq!(bar_step(89.0), 80);
    assert_eq!(bar_step(90.0), 100);
    assert_eq!(bar_step(130.0), 100);
    assert_eq!(bar_step(-5.0), 0);
}

const SHAPES: [(Stage, Lineage, bool); 7] = [
    (Stage::Egg, Lineage::Standard, false),
    (Stage::Larva, Lineage::Standard, false),
    (Stage::Larva, Lineage::Standard, true),
    (Stage::Adult, Lineage::Standard, false),
    (Stage::Elder, Lineage::Standard, false),
    (Stage::Adult, Lineage::Ostrich, false),
    (Stage::Elder, Lineage::Ostrich, false),
];

/// Every command picture renders for 200 bodies of each shape and differs
/// from the others; the creature is shrunk to fit the canvas.
#[test]
fn every_command_picture_renders_for_every_body() {
    for seed in 0..200u64 {
        let g = Genome::from_seed(seed);
        let b = Build::from_index(seed as usize);
        let t = Types::single(Element::from_index(seed as usize % Element::COUNT));
        for (stage, lineage, hint) in SHAPES {
            let fit = body_fit(&g, stage, b, lineage, hint);
            assert!(fit.top < fit.torso_y && fit.torso_y < fit.ground, "{fit:?}");
            let creature = render_svg(&g, stage, b, lineage, t, 50, hint);
            let mut seen = std::collections::BTreeSet::new();
            for a in command_actions(stage == Stage::Egg) {
                let scale = scale_of(&render_action_svg(&creature, fit, a));
                assert!(scale > 0.2 && scale <= 0.72, "{a:?} {scale}");
                let svg = render_action_svg(&creature, fit, a);
                assert!(seen.insert(svg.clone()), "{a:?} repeats");
                if seed % 50 == 0 {
                    let png = render_png(&svg, 64).unwrap();
                    assert!(png.starts_with(b"\x89PNG"));
                }
            }
        }
    }
}

#[test]
fn egg_fit_is_the_shell() {
    let g = Genome::from_seed(3);
    let fit = body_fit(&g, Stage::Egg, Build::Sturdy, Lineage::Standard, false);
    assert!(fit.face.is_none());
    let larva = body_fit(&g, Stage::Larva, Build::Sturdy, Lineage::Standard, false);
    assert!(larva.face.is_some());
}

/// The creature group's scale in an action SVG.
fn scale_of(svg: &str) -> f32 {
    let i = svg.find(") scale(").expect("creature group") + 8;
    svg[i..].split(')').next().unwrap().parse().unwrap()
}
