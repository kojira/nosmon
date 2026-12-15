//! Cheeks (5). Face-local space, under the outer corners of the eyes.

use crate::genome::Cheeks;
use crate::palette::Palette;
use crate::parts::eyes::{EX, EY};
use crate::parts::shapes::swirl_d;
use crate::svg::{n, Svg};

const CX: f32 = EX + 12.0;
const CY: f32 = EY + 16.0;

pub fn draw(svg: &mut Svg, cheeks: Cheeks, pal: &Palette) {
    let c = pal.cheek.hex();
    for s in [-1.0f32, 1.0] {
        let x = s * CX;
        match cheeks {
            Cheeks::None => {}
            Cheeks::Blush => svg.ellipse(x, CY, 9.0, 5.5, &format!("{c}aa"), false),
            Cheeks::Spiral => svg.line_c(&swirl_d(x, CY, 6.0), 2.0, &c),
            Cheeks::Freckles => {
                for (dx, dy) in [(-4.0, -2.0), (3.0, -3.0), (0.0, 2.0)] {
                    svg.circle(x + dx, CY + dy, 1.6, &pal.body.darken(0.35).hex(), false);
                }
            }
            Cheeks::Stripes => {
                for dx in [-4.0f32, 0.0, 4.0] {
                    let d = format!("M{} {}l-3 6", n(x + dx + 1.5), n(CY - 3.0));
                    svg.line_c(&d, 2.0, &c);
                }
            }
        }
    }
}
