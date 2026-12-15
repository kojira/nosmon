//! Decides which element ornaments are shown so busy combinations (fire mane,
//! wings, cane, ...) do not pile up.
//!
//! Rules:
//! - Every ornament occupies one or more [`Slot`]s; a slot holds one thing.
//! - Slots already used by the creature itself (cane, wing arms) are reserved.
//! - Priority: primary ornaments in genome order, then the secondary.
//! - At most [`max_ornaments`] per creature; when a secondary is shown, one
//!   of those places is kept for it.
//! - An ornament whose slots are taken is skipped, not moved.

use crate::model::{Element, Stage, Types};

/// Places around the creature. Left/right are as seen on the canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// On top of the head.
    Top,
    /// Upper side of the head.
    SideL,
    SideR,
    /// Behind the body, where a tail sits (right) or its mirror (left).
    BackL,
    BackR,
    /// Lower front of the body.
    LowL,
    LowR,
    /// On the ground under the creature.
    Ground,
    /// Large shape wrapping head or body (mane, wings, aura).
    Wrap,
}

impl Slot {
    /// Slot after mirroring around the vertical centre line.
    pub fn mirror(self) -> Slot {
        match self {
            Slot::SideL => Slot::SideR,
            Slot::SideR => Slot::SideL,
            Slot::BackL => Slot::BackR,
            Slot::BackR => Slot::BackL,
            Slot::LowL => Slot::LowR,
            Slot::LowR => Slot::LowL,
            s => s,
        }
    }
}

/// Slots used by ornament `k` (0..3) of element `e`, unmirrored.
pub fn slots(e: Element, k: usize) -> &'static [Slot] {
    use Element::*;
    use Slot::*;
    match (e, k) {
        (Grass, 0) | (Thunder, 1) | (Water, 0) | (Fire, 2) | (Wind, 1) => &[Top],
        (Earth, 2) | (Robo, 0) | (Ice, 0) | (Light, 0) | (Dark, 0) | (Normal, 1) => &[Top],
        (Fire, 0) => &[Wrap, Top],
        (Light, 2) => &[Wrap],
        (Wind, 0) | (Flying, 0) => &[Wrap],
        (Thunder, 0) | (Fire, 1) | (Earth, 0) => &[BackR],
        (Flying, 1) => &[SideL],
        (Flying, 2) => &[LowL, Ground],
        (Earth, 1) | (Dark, 1) => &[Ground],
        (Grass, 2) | (Water, 2) | (Wind, 2) | (Robo, 1) | (Ice, 2) | (Normal, 2) => &[LowL],
        _ => &[SideR],
    }
}

/// Upper bound on ornaments (primary + secondary) per stage.
pub fn max_ornaments(stage: Stage) -> usize {
    match stage {
        Stage::Egg => 2,
        Stage::Larva | Stage::Adult | Stage::Elder => 3,
    }
}

/// Number of ornaments of the primary element wanted at each stage.
pub fn primary_count(stage: Stage) -> usize {
    match stage {
        Stage::Egg => 1,
        Stage::Larva => 2,
        Stage::Adult | Stage::Elder => 3,
    }
}

/// One ornament chosen to be drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub element: Element,
    pub k: usize,
    /// Secondary ornaments are drawn mirrored and smaller.
    pub secondary: bool,
}

/// The chosen ornaments and every slot they (and the creature) occupy.
#[derive(Debug, Clone, Default)]
pub struct Plan {
    pub placed: Vec<Placed>,
    pub used: Vec<Slot>,
}

impl Plan {
    pub fn uses(&self, s: Slot) -> bool {
        self.used.contains(&s)
    }

    fn try_place(&mut self, p: Placed) -> bool {
        let want: Vec<Slot> = slots(p.element, p.k)
            .iter()
            .map(|&s| if p.secondary { s.mirror() } else { s })
            .collect();
        if want.iter().any(|s| self.used.contains(s)) {
            return false;
        }
        self.used.extend(want);
        self.placed.push(p);
        true
    }
}

/// Builds the plan. `pick` rotates which primary ornament comes first;
/// `reserved` lists slots the creature already fills.
pub fn plan(types: Types, stage: Stage, pick: usize, reserved: &[Slot]) -> Plan {
    let mut p = Plan {
        placed: vec![],
        used: reserved.to_vec(),
    };
    let secondary = types.secondary.filter(|&e| e != types.primary);
    let cap = max_ornaments(stage);
    let room = if secondary.is_some() { cap - 1 } else { cap };
    let want = primary_count(stage).min(room);
    for k in 0..3 {
        if p.placed.len() >= want {
            break;
        }
        p.try_place(Placed {
            element: types.primary,
            k: (pick + k) % 3,
            secondary: false,
        });
    }
    if let Some(e) = secondary {
        for k in 0..3 {
            let placed = p.try_place(Placed {
                element: e,
                k: (pick + k) % 3,
                secondary: true,
            });
            if placed {
                break;
            }
        }
    }
    p
}
