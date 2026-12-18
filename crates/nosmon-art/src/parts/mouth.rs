//! Mouths (14). Face-local space, centred at (0, MY). Every kind is kept
//! small (about 14 units wide) so the face reads soft and young.

use crate::genome::Mouth;
use crate::palette::OUTLINE;
use crate::svg::{n, Svg};

pub const MY: f32 = 16.0;
const RED: &str = "#e2707e";
const PINK: &str = "#ff8fa8";
const TONGUE: &str = "#ff9aa8";
const INSIDE: &str = "#9a4452";
const W: &str = "#ffffff";

pub fn draw(svg: &mut Svg, mouth: Mouth) {
    let y = MY;
    match mouth {
        Mouth::Normal => svg.line(&format!("M-5 {}Q0 {} 5 {}", n(y), n(y + 4.5), n(y)), 3.5),
        Mouth::PinkLips => {
            let d = format!(
                "M-6 {y0}Q-3 {t} 0 {m}Q3 {t} 6 {y0}Q0 {b} -6 {y0}Z",
                y0 = n(y),
                t = n(y - 3.5),
                m = n(y - 1.5),
                b = n(y + 6.0)
            );
            svg.path(&d, PINK);
            svg.circle(-2.5, y + 2.5, 1.0, W, false);
        }
        Mouth::ThickLips => {
            let d = format!(
                "M-7 {y0}Q0 {t} 7 {y0}Q0 {b} -7 {y0}Z",
                y0 = n(y + 1.0),
                t = n(y - 4.0),
                b = n(y + 8.0)
            );
            svg.path(&d, RED);
            svg.line(
                &format!("M-6 {}Q0 {} 6 {}", n(y + 1.0), n(y + 2.0), n(y + 1.0)),
                2.0,
            );
            svg.circle(-3.0, y + 3.5, 1.0, W, false);
        }
        Mouth::Smile => {
            let d = format!("M-7 {}Q0 {} 7 {}Z", n(y - 1.0), n(y + 10.0), n(y - 1.0));
            svg.path(&d, INSIDE);
            svg.fill(
                &format!(
                    "M-3.5 {}Q0 {} 3.5 {}Q0 {} -3.5 {}Z",
                    n(y + 3.5),
                    n(y + 1.5),
                    n(y + 3.5),
                    n(y + 6.5),
                    n(y + 3.5)
                ),
                TONGUE,
            );
        }
        Mouth::Omega => svg.line(&omega_d(y, 6.0, 4.5), 3.5),
        Mouth::Frown => svg.line(
            &format!("M-5 {}Q0 {} 5 {}", n(y + 3.0), n(y - 2.5), n(y + 3.0)),
            3.5,
        ),
        Mouth::Fang => {
            svg.line(&omega_d(y, 5.5, 4.0), 3.5);
            let d = format!("M2 {}L4 {}L5.5 {}Z", n(y + 1.5), n(y + 6.0), n(y + 1.0));
            svg.path(&d, W);
        }
        Mouth::Bucktooth => {
            svg.line(&format!("M-5 {}Q0 {} 5 {}", n(y), n(y + 2.0), n(y)), 3.5);
            svg.path(
                &format!("M-3 {a}V{b}H3V{a}", a = n(y + 1.5), b = n(y + 6.5)),
                W,
            );
            svg.line(&format!("M0 {}V{}", n(y + 1.5), n(y + 6.5)), 2.0);
        }
        Mouth::Pursed => svg.ellipse(0.0, y + 1.5, 2.8, 2.4, PINK, true),
        Mouth::Tongue => {
            svg.line(&omega_d(y, 5.5, 4.0), 3.5);
            let d = format!(
                "M0.5 {}Q0 {} 3 {}Q6 {} 5.5 {}",
                n(y + 2.0),
                n(y + 8.5),
                n(y + 8.0),
                n(y + 7.0),
                n(y + 1.5)
            );
            svg.path(&d, TONGUE);
        }
        Mouth::Open => {
            svg.ellipse(0.0, y + 2.5, 4.5, 5.0, INSIDE, true);
            svg.ellipse(0.0, y + 5.0, 2.6, 1.6, TONGUE, false);
        }
        Mouth::Jagged => {
            let d = format!(
                "M-7 {a}L-4.5 {b}L-2 {a}L0.5 {b}L3 {a}L5.5 {b}L7 {a}",
                a = n(y),
                b = n(y + 3.5)
            );
            svg.line(&d, 3.0);
        }
        Mouth::Beak => {
            let d = format!(
                "M-6 {a}Q0 {t} 6 {a}L0 {b}Z",
                a = n(y - 1.0),
                t = n(y - 5.0),
                b = n(y + 6.0)
            );
            svg.path(&d, "#f6b23a");
            svg.line(&format!("M-5 {}L5 {}", n(y + 0.5), n(y + 0.5)), 2.0);
        }
        Mouth::Whiskers => {
            svg.line(&omega_d(y, 5.0, 3.5), 3.0);
            for s in [-1.0f32, 1.0] {
                for dy in [-3.0f32, 1.5] {
                    let d = format!(
                        "M{} {}l{} {}",
                        n(s * 13.0),
                        n(y + dy),
                        n(s * 11.0),
                        n(dy * 0.8)
                    );
                    svg.line_c(&d, 1.4, OUTLINE);
                }
            }
        }
    }
}

/// ω-shaped mouth: two small bumps, `half` wide each side, `drop` deep.
fn omega_d(y: f32, half: f32, drop: f32) -> String {
    format!(
        "M{l} {y0}Q{a} {b} 0 {y0}Q{c} {b} {r} {y0}",
        l = n(-half),
        a = n(-half / 2.0),
        b = n(y + drop),
        y0 = n(y),
        c = n(half / 2.0),
        r = n(half)
    )
}
