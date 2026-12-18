//! Cheeks (5). Face-local space, under the outer corners of the eyes.

use crate::genome::Cheeks;
use crate::palette::{Palette, Rgb};
use crate::parts::eyes::{EX, EY};
use crate::parts::shapes::swirl_d;
use crate::svg::{n, Svg};

const CX: f32 = EX + 10.0;
const CY: f32 = EY + 21.0;
/// Id of the blur filter that softens blush edges.
const SOFT: &str = "cheekSoft";

pub fn draw(svg: &mut Svg, cheeks: Cheeks, pal: &Palette) {
    if cheeks == Cheeks::None {
        return;
    }
    svg.raw(&format!(
        r#"<defs><filter id="{SOFT}" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="1.6"/></filter></defs>"#
    ));
    let c = pal.cheek.hex();
    let deep = pal.cheek.mix(Rgb::from_hex(0xe0607a), 0.45).hex();
    for s in [-1.0f32, 1.0] {
        let x = s * CX;
        match cheeks {
            Cheeks::None => {}
            Cheeks::Blush => {
                blush(svg, x, 10.0, 6.0, &format!("{c}cc"));
                hatch(svg, x, 1.4, "#ffffffb0");
            }
            Cheeks::Spiral => svg.line_c(&swirl_d(x, CY, 6.0), 2.0, &deep),
            Cheeks::Freckles => {
                blush(svg, x, 8.0, 5.0, &format!("{c}66"));
                for (dx, dy) in [(-4.0, -2.0), (3.0, -3.0), (0.0, 2.0)] {
                    svg.circle(x + dx, CY + dy, 1.4, &pal.body.darken(0.3).hex(), false);
                }
            }
            Cheeks::Stripes => {
                blush(svg, x, 9.0, 5.5, &format!("{c}88"));
                hatch(svg, x, 1.6, &deep);
            }
        }
    }
}

/// Soft-edged blush oval.
fn blush(svg: &mut Svg, x: f32, rx: f32, ry: f32, fill: &str) {
    svg.raw(&format!(
        r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{fill}" filter="url(#{SOFT})"/>"#,
        n(x),
        n(CY),
        n(rx),
        n(ry)
    ));
}

/// Three short slanted strokes, the hand-drawn blush marks.
fn hatch(svg: &mut Svg, x: f32, width: f32, color: &str) {
    for dx in [-4.0f32, 0.0, 4.0] {
        let d = format!("M{} {}l-2.4 5", n(x + dx + 1.2), n(CY - 2.5));
        svg.line_c(&d, width, color);
    }
}
