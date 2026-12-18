//! Face assembly: eyes, brows, mouth and cheeks placed at the face anchor.

use crate::genome::{Eyes, Genome};
use crate::palette::Palette;
use crate::parts::anchors::Anchors;
use crate::parts::{brows, cheeks, eyes, mouth};
use crate::svg::{n, Svg};

/// Faces are drawn this much larger than the body's face scale, for a
/// rounder, younger look.
pub const FACE_GROW: f32 = 1.22;
/// How far the face sits below the body's face anchor, in face units.
pub const FACE_DROP: f32 = 6.0;
/// Extra scale for the mouth inside the face.
const MOUTH_GROW: f32 = 1.3;

pub fn draw(svg: &mut Svg, g: &Genome, a: &Anchors, pal: &Palette, bushy_brows: bool) {
    svg.open_group(&format!(
        "translate({} {}) scale({})",
        n(a.face.0),
        n(a.face.1 + FACE_DROP * a.face_scale),
        n(a.face_scale * FACE_GROW)
    ));
    cheeks::draw(svg, g.cheeks, pal);
    eyes::draw(svg, g.eyes, pal);
    brows::draw(svg, g.brows, bushy_brows, g.eyes == Eyes::Cyclops);
    // Mouths are drawn a little larger around their own centre so they
    // read next to the big eyes.
    svg.open_group(&format!(
        "translate(0 {my}) scale({MOUTH_GROW}) translate(0 -{my})",
        my = n(mouth::MY)
    ));
    mouth::draw(svg, g.mouth);
    svg.close_group();
    svg.close_group();
}
