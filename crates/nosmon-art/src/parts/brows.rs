//! Eyebrows (10). Face-local space, above the eyes.

use crate::genome::Brows;
use crate::palette::OUTLINE;
use crate::parts::eyes::{EX, EY};
use crate::svg::{n, Svg};

/// Brow line, clear of the tallest eye and its lash line.
const BY: f32 = EY - 25.0;

/// `bushy` makes every brow thicker (elder trait).
pub fn draw(svg: &mut Svg, brows: Brows, bushy: bool) {
    let extra = if bushy { 3.0 } else { 0.0 };
    if brows == Brows::Unibrow {
        let d = format!(
            "M{} {}Q{} {} {} {}",
            n(-EX - 10.0),
            n(BY + 2.0),
            n(0.0),
            n(BY - 4.0),
            n(EX + 10.0),
            n(BY + 2.0)
        );
        svg.line(&d, 4.5 + extra);
        return;
    }
    if brows == Brows::None && !bushy {
        return;
    }
    for side in [-1.0f32, 1.0] {
        let x = side * EX;
        // `inner` is toward the nose, `outer` away from it.
        let (ix, ox) = (x - side * 8.0, x + side * 8.0);
        let line = |svg: &mut Svg, iy: f32, oy: f32, w: f32| {
            let d = format!("M{} {}L{} {}", n(ix), n(BY + iy), n(ox), n(BY + oy));
            svg.line(&d, w + extra);
        };
        match brows {
            Brows::None => line(svg, 0.0, 0.0, 4.0),
            Brows::Normal => {
                let d = format!(
                    "M{} {}Q{} {} {} {}",
                    n(ix),
                    n(BY + 1.0),
                    n(x),
                    n(BY - 3.0),
                    n(ox),
                    n(BY + 1.0)
                );
                svg.line(&d, 3.5 + extra);
            }
            Brows::Thick => line(svg, 0.0, -1.5, 5.5),
            Brows::Thin => {
                let d = format!(
                    "M{} {}Q{} {} {} {}",
                    n(ix),
                    n(BY),
                    n(x),
                    n(BY - 3.0),
                    n(ox),
                    n(BY)
                );
                svg.line(&d, 2.0 + extra);
            }
            Brows::Bushy => {
                for k in 0..4 {
                    let t = k as f32 / 3.0;
                    let px = ix + (ox - ix) * t;
                    let d = format!(
                        "M{} {}l{} -7",
                        n(px - side * 2.0),
                        n(BY + 3.0),
                        n(side * 4.0)
                    );
                    svg.line(&d, 3.0 + extra);
                }
            }
            Brows::Sad => line(svg, -2.5, 1.5, 3.5),
            Brows::Angry => line(svg, 2.0, -2.5, 4.0),
            Brows::Maro => svg.ellipse(x, BY - 2.0, 5.5 + extra, 4.0 + extra * 0.5, OUTLINE, false),
            Brows::Worried => {
                let d = format!(
                    "M{} {}Q{} {} {} {}",
                    n(ix),
                    n(BY - 3.0),
                    n(x),
                    n(BY - 2.5),
                    n(ox),
                    n(BY + 2.0)
                );
                svg.line(&d, 3.5 + extra);
            }
            Brows::Unibrow => unreachable!("handled above"),
        }
    }
}
