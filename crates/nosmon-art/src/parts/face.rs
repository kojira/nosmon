//! Face assembly: eyes, brows, mouth and cheeks placed at the face anchor.

use crate::genome::{Eyes, Genome};
use crate::palette::Palette;
use crate::parts::anchors::Anchors;
use crate::parts::{brows, cheeks, eyes, mouth};
use crate::svg::{n, Svg};

pub fn draw(svg: &mut Svg, g: &Genome, a: &Anchors, pal: &Palette, bushy_brows: bool) {
    svg.open_group(&format!(
        "translate({} {}) scale({})",
        n(a.face.0),
        n(a.face.1),
        n(a.face_scale)
    ));
    cheeks::draw(svg, g.cheeks, pal);
    eyes::draw(svg, g.eyes, pal);
    brows::draw(svg, g.brows, bushy_brows, g.eyes == Eyes::Cyclops);
    mouth::draw(svg, g.mouth);
    svg.close_group();
}
