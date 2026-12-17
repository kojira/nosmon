//! Deterministic nosmon art: genome → SVG → PNG.

mod creature;
mod geom;
mod svg;
mod variants;

pub mod action;
mod action_kinds;
pub mod doctor;
pub mod genome;
pub mod model;
pub mod palette;
pub mod parts;
pub mod png;
pub mod render;
pub mod sheet;
pub mod sheet_actions;
pub mod tile;

pub use action::{bar_step, render_action_svg, Action, Food, PlayKind, StatusBars};
pub use genome::Genome;
pub use model::{Build, Element, Lineage, Stage, Types};
pub use png::render_png;
pub use render::{body_fit, render_svg, BodyFit};
