//! Deterministic nosmon art: genome → SVG → PNG.

mod creature;
mod geom;
mod svg;
mod variants;

pub mod action;
mod action_kinds;
pub mod color_sets;
pub mod debut;
pub mod dex_page;
pub mod doctor;
pub mod genome;
pub mod model;
pub mod palette;
pub mod parts;
pub mod png;
pub mod portrait;
pub mod portrait_clean;
pub mod render;
pub mod sheet;
pub mod sheet_actions;
pub mod tile;

pub use action::{bar_step, render_action_svg, Action, Food, PlayKind, StatusBars};
pub use debut::{debut_svg, render_debut_png, DEBUT_SIZE};
pub use dex_page::{render_dex_card_png, render_dex_page_png, DexCell, DEX_PAGE};
pub use genome::Genome;
pub use model::{Build, Element, Lineage, Stage, Types};
pub use png::render_png;
pub use portrait::{portrait_fit, portrait_svg, render_portrait_action_svg};
pub use portrait_clean::{clean_portrait, CleanError, PORTRAIT_SIZE};
pub use render::{body_fit, render_svg, BodyFit};
