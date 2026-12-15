//! Non-genetic render inputs: growth stage, build and elemental types.

use crate::variants::variants;

variants! {
    /// Growth stage. Egg has no face; larva has no limbs.
    Stage { Egg, Larva, Adult, Elder }
}

variants! {
    /// Body build decided at adulthood (sturdy / nimble / clever / sulky).
    Build { Sturdy, Nimble, Clever, Sulky }
}

variants! {
    /// Evolution line, independent of [`Build`]. `Standard` is the original
    /// blob silhouette; more lines (snake, bird, ...) can be appended later.
    Lineage { Standard, Ostrich }
}

variants! {
    /// The 12 elements.
    Element { Grass, Thunder, Water, Fire, Wind, Earth, Flying, Robo, Ice, Light, Dark, Normal }
}

/// Primary element plus an optional secondary element that is shown as one
/// small ornament. Whether the secondary is strong enough to show is decided
/// by the caller (game rules), not by the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Types {
    pub primary: Element,
    pub secondary: Option<Element>,
}

impl Types {
    pub fn single(primary: Element) -> Self {
        Types {
            primary,
            secondary: None,
        }
    }
}

impl Build {
    /// Horizontal / vertical scale applied to the adult body frame.
    pub fn aspect(self) -> (f32, f32) {
        match self {
            Build::Sturdy => (1.12, 0.94),
            Build::Nimble => (0.86, 1.06),
            Build::Clever => (0.96, 1.0),
            Build::Sulky => (1.0, 0.9),
        }
    }
}

impl Stage {
    /// Size multiplier for element ornaments; they grow with the stage.
    pub fn ornament_scale(self) -> f32 {
        match self {
            Stage::Egg => 0.6,
            Stage::Larva => 0.8,
            Stage::Adult => 1.0,
            Stage::Elder => 1.1,
        }
    }
}
