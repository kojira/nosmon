//! `--mode actions`: every eating, play and bath picture for a few creatures;
//! `--mode commands`: the other command pictures.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::action::{render_action_svg, Action, Food, PlayKind, StatusBars};
use crate::model::{Build, Element, Lineage, Stage, Types};
use crate::render::{body_fit, render_svg};
use crate::Genome;

/// Every action, in sheet column order.
pub fn all_actions() -> Vec<Action> {
    let mut v: Vec<Action> = Food::ALL.into_iter().map(Action::Feed).collect();
    v.push(Action::Snack);
    v.extend(PlayKind::ALL.into_iter().map(Action::Play));
    v.push(Action::Bath);
    v
}

/// Rows: two larvae, three standard adults and an ostrich adult from `seed`;
/// columns: every action. Returns (svgs, columns).
pub fn build(seed: u64) -> (Vec<String>, usize) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let rows = [
        (Stage::Larva, Lineage::Standard, false),
        (Stage::Larva, Lineage::Standard, true),
        (Stage::Adult, Lineage::Standard, false),
        (Stage::Adult, Lineage::Standard, false),
        (Stage::Elder, Lineage::Standard, false),
        (Stage::Adult, Lineage::Ostrich, false),
    ];
    let actions = all_actions();
    let mut v = Vec::new();
    for (stage, lineage, hint) in rows {
        let g = Genome::from_seed(rng.random());
        let t = Types::single(Element::from_index(rng.random_range(0..Element::COUNT)));
        let b = Build::from_index(rng.random_range(0..Build::COUNT));
        let creature = render_svg(&g, stage, b, lineage, t, 0, hint);
        let fit = body_fit(&g, stage, b, lineage, hint);
        v.extend(
            actions
                .iter()
                .map(|&a| render_action_svg(&creature, fit, a)),
        );
    }
    (v, actions.len())
}

/// The command pictures added beside eating, play and bath, with two
/// sample status cards.
pub fn command_actions(egg: bool) -> Vec<Action> {
    let status = if egg {
        vec![
            Action::Status(StatusBars::Egg(20)),
            Action::Status(StatusBars::Egg(80)),
        ]
    } else {
        vec![
            Action::Status(StatusBars::Hatched([80, 60, 100, 20, 40])),
            Action::Status(StatusBars::Hatched([20, 100, 40, 80, 0])),
        ]
    };
    let mut v = vec![
        Action::Warm,
        Action::Toilet,
        Action::Rest,
        Action::Outing,
        Action::Help,
    ];
    v.extend(status);
    v
}

/// `--mode commands`: rows two larvae, two adults, an elder, an ostrich
/// adult and two eggs (few and many cracks); columns: [`command_actions`].
pub fn build_commands(seed: u64) -> (Vec<String>, usize) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let rows = [
        (Stage::Larva, Lineage::Standard, false, 0),
        (Stage::Larva, Lineage::Standard, true, 0),
        (Stage::Adult, Lineage::Standard, false, 0),
        (Stage::Adult, Lineage::Standard, false, 0),
        (Stage::Elder, Lineage::Standard, false, 0),
        (Stage::Adult, Lineage::Ostrich, false, 0),
        (Stage::Egg, Lineage::Standard, false, 25),
        (Stage::Egg, Lineage::Standard, false, 75),
    ];
    let cols = command_actions(false).len();
    let mut v = Vec::new();
    for (stage, lineage, hint, warmth) in rows {
        let g = Genome::from_seed(rng.random());
        let t = Types::single(Element::from_index(rng.random_range(0..Element::COUNT)));
        let b = Build::from_index(rng.random_range(0..Build::COUNT));
        let creature = render_svg(&g, stage, b, lineage, t, warmth, hint);
        let fit = body_fit(&g, stage, b, lineage, hint);
        let actions = command_actions(stage == Stage::Egg);
        v.extend(
            actions
                .iter()
                .map(|&a| render_action_svg(&creature, fit, a)),
        );
    }
    (v, cols)
}
