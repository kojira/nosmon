//! Deterministic nosmon art: genome → SVG → PNG.

mod creature;
mod geom;
mod svg;
mod variants;

pub mod action;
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

pub use action::{render_action_svg, Action, Food, PlayKind};
pub use genome::Genome;
pub use model::{Build, Element, Lineage, Stage, Types};
pub use png::render_png;
pub use render::{body_fit, render_svg, BodyFit};
