//! `--mode actions`: every eating, play and bath picture for a few creatures.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::action::{render_action_svg, Action, Food, PlayKind};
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
