//! Mouths (14). Face-local space, centred at (0, MY).

use crate::genome::Mouth;
use crate::palette::OUTLINE;
use crate::svg::{n, Svg};

pub const MY: f32 = 16.0;
const RED: &str = "#d9475a";
const PINK: &str = "#ff7f9e";
const TONGUE: &str = "#ff9aa8";
const W: &str = "#ffffff";

pub fn draw(svg: &mut Svg, mouth: Mouth) {
    let y = MY;
    match mouth {
        Mouth::Normal => svg.line(&format!("M-7 {}Q0 {} 7 {}", n(y), n(y + 6.0), n(y)), 3.5),
        Mouth::PinkLips => {
            let d = format!(
                "M-10 {y0}Q-5 {t} 0 {m}Q5 {t} 10 {y0}Q0 {b} -10 {y0}Z",
                y0 = n(y),
                t = n(y - 6.0),
                m = n(y - 3.0),
                b = n(y + 10.0)
            );
            svg.path(&d, PINK);
            svg.line(
                &format!("M-9 {}Q0 {} 9 {}", n(y + 1.0), n(y + 3.0), n(y + 1.0)),
                2.0,
            );
            svg.circle(-4.0, y + 4.5, 1.5, W, false);
        }
        Mouth::ThickLips => {
            svg.ellipse(0.0, y - 1.0, 13.0, 5.5, RED, true);
            svg.ellipse(0.0, y + 6.0, 12.0, 5.5, RED, true);
            svg.circle(-5.0, y + 5.0, 1.8, W, false);
        }
        Mouth::Smile => {
            let d = format!("M-11 {}Q0 {} 11 {}Z", n(y - 2.0), n(y + 16.0), n(y - 2.0));
            svg.path(&d, "#8a2f3e");
            svg.fill(
                &format!(
                    "M-5 {}Q0 {} 5 {}Q0 {} -5 {}Z",
                    n(y + 6.0),
                    n(y + 3.0),
                    n(y + 6.0),
                    n(y + 10.0),
                    n(y + 6.0)
                ),
                TONGUE,
            );
        }
        Mouth::Omega => {
            let d = format!(
                "M-12 {y0}Q-6 {b} 0 {y0}Q6 {b} 12 {y0}",
                y0 = n(y),
                b = n(y + 9.0)
            );
            svg.line(&d, 3.5);
        }
        Mouth::Frown => svg.line(
            &format!("M-9 {}Q0 {} 9 {}", n(y + 5.0), n(y - 4.0), n(y + 5.0)),
            3.5,
        ),
        Mouth::Fang => {
            svg.line(&format!("M-9 {}Q0 {} 9 {}", n(y), n(y + 5.0), n(y)), 3.5);
            let d = format!("M3 {}L6 {}L8 {}Z", n(y + 2.0), n(y + 9.0), n(y + 1.0));
            svg.path(&d, W);
        }
        Mouth::Bucktooth => {
            svg.line(&format!("M-9 {}Q0 {} 9 {}", n(y), n(y + 3.0), n(y)), 3.5);
            svg.path(
                &format!("M-5 {a}V{b}H5V{a}", a = n(y + 2.0), b = n(y + 10.0)),
                W,
            );
            svg.line(&format!("M0 {}V{}", n(y + 2.0), n(y + 10.0)), 2.0);
        }
        Mouth::Pursed => {
            svg.ellipse(0.0, y + 2.0, 4.0, 3.5, PINK, true);
        }
        Mouth::Tongue => {
            svg.line(&format!("M-9 {}Q0 {} 9 {}", n(y), n(y + 5.0), n(y)), 3.5);
            let d = format!(
                "M0 {}Q-1 {} 5 {}Q10 {} 8 {}",
                n(y + 3.0),
                n(y + 14.0),
                n(y + 13.0),
                n(y + 11.0),
                n(y + 2.0)
            );
            svg.path(&d, TONGUE);
        }
        Mouth::Open => {
            svg.ellipse(0.0, y + 3.0, 7.0, 8.0, "#8a2f3e", true);
            svg.ellipse(0.0, y + 7.0, 4.0, 2.5, TONGUE, false);
        }
        Mouth::Jagged => {
            let d = format!(
                "M-12 {a}L-8 {b}L-4 {a}L0 {b}L4 {a}L8 {b}L12 {a}",
                a = n(y),
                b = n(y + 6.0)
            );
            svg.line(&d, 3.5);
        }
        Mouth::Beak => {
            let d = format!(
                "M-10 {a}Q0 {t} 10 {a}L0 {b}Z",
                a = n(y - 2.0),
                t = n(y - 8.0),
                b = n(y + 10.0)
            );
            svg.path(&d, "#f6b23a");
            svg.line(&format!("M-9 {}L9 {}", n(y), n(y)), 2.0);
        }
        Mouth::Whiskers => {
            svg.line(
                &format!(
                    "M-7 {}Q-3.5 {} 0 {}Q3.5 {} 7 {}",
                    n(y),
                    n(y + 5.0),
                    n(y),
                    n(y + 5.0),
                    n(y)
                ),
                3.0,
            );
            for s in [-1.0f32, 1.0] {
                for dy in [-4.0f32, 2.0] {
                    let d = format!(
                        "M{} {}l{} {}",
                        n(s * 16.0),
                        n(y + dy),
                        n(s * 14.0),
                        n(dy * 0.8)
                    );
                    svg.line_c(&d, 2.0, OUTLINE);
                }
            }
        }
    }
}
