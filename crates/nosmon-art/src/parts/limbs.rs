//! Arms (7) and legs (7), attached at shoulder / hip anchors. Right-side
//! parts are drawn in local space and mirrored for the left.

use crate::genome::{Arms, Legs};
use crate::palette::Palette;
use crate::parts::anchors::{Anchors, Pt};
use crate::svg::{n, Svg};

const ROBO: &str = "#b8c2cc";
const CLAW: &str = "#fff8e8";
/// Arms are drawn a little small so the head reads as the main mass.
const ARM_SCALE: f32 = 0.88;

fn mirrored(svg: &mut Svg, at: [Pt; 2], scale: f32, f: impl Fn(&mut Svg)) {
    for (i, (x, y)) in at.iter().enumerate() {
        let m = if i == 0 { " scale(-1 1)" } else { "" };
        svg.open_group(&format!(
            "translate({} {}) scale({}){m}",
            n(*x),
            n(*y),
            n(scale)
        ));
        f(svg);
        svg.close_group();
    }
}

/// Whether the arm type sits behind the body (wings) or in front.
pub fn arms_behind(arms: Arms) -> bool {
    arms == Arms::Wings
}

pub fn draw_arms(svg: &mut Svg, arms: Arms, a: &Anchors, pal: &Palette) {
    let body = pal.body.hex();
    let dark = pal.body.deepen(0.18).hex();
    let accent = pal.pattern.hex();
    mirrored(svg, a.shoulders, ARM_SCALE, |svg| match arms {
        Arms::None => {}
        Arms::Nub => svg.path("M-6 -8Q14 -8 14 4Q14 14 -4 10Z", &body),
        Arms::Long => {
            svg.path(
                "M-6 -8Q20 -6 24 14Q26 26 18 26Q11 26 10 18Q8 8 -4 8Z",
                &body,
            );
        }
        Arms::Wings => {
            svg.path(
                "M-10 -14Q24 -40 46 -28Q38 -20 42 -12Q30 -8 34 2Q18 4 -8 8Z",
                &accent,
            );
            svg.line("M2 -10Q20 -22 36 -22M4 0Q18 -8 28 -8", 2.5);
        }
        Arms::Flippers => svg.path("M-6 -8Q30 -4 34 20Q18 20 -4 10Z", &dark),
        Arms::Claws => {
            // A round paw with three soft toe beans (no sharp claws).
            svg.path("M-6 -8Q18 -8 20 8Q20 18 -4 12Z", &body);
            for (x, y) in [(12.0, 11.0), (16.0, 7.0), (17.0, 1.0)] {
                svg.circle(x, y, 2.2, CLAW, false);
            }
        }
        Arms::RoboArm => {
            // A short metal arm ending in a round mitten (no pincers).
            svg.path("M-6 -5H14V5H-6Z", ROBO);
            svg.circle(22.0, 2.0, 9.0, ROBO, true);
            svg.circle(22.0, 2.0, 2.5, "#7d8a96", false);
        }
    });
}

/// Legs are drawn before the body so the body overlaps their tops; treads
/// and flippers sit in front.
pub fn legs_in_front(legs: Legs) -> bool {
    matches!(legs, Legs::Treads | Legs::Flippers)
}

pub fn draw_legs(svg: &mut Svg, legs: Legs, a: &Anchors, pal: &Palette) {
    let body = pal.body.hex();
    let dark = pal.body.deepen(0.22).hex();
    let feet = [(a.hips[0].0, a.ground - 6.0), (a.hips[1].0, a.ground - 6.0)];
    match legs {
        Legs::None | Legs::TailOnly => {}
        Legs::Stubby => mirrored(svg, feet, 1.0, |svg| {
            svg.path("M-11 -4V6Q-14 16 0 16Q14 16 11 6V-4Z", &body);
        }),
        Legs::Long => mirrored(svg, feet, 1.0, |svg| {
            svg.path("M-7 -8V12Q-15 24 0 24Q15 24 9 14V-8Z", &body);
        }),
        Legs::FourLegs => {
            let inner = [
                (a.hips[0].0 + 18.0, a.ground - 4.0),
                (a.hips[1].0 - 18.0, a.ground - 4.0),
            ];
            mirrored(svg, inner, 1.0, |svg| {
                svg.path("M-8 -4V8Q-9 15 0 15Q9 15 8 8V-4Z", &dark)
            });
            mirrored(svg, feet, 1.0, |svg| {
                svg.path("M-10 -6V8Q-11 16 0 16Q11 16 10 8V-6Z", &body);
            });
        }
        Legs::Flippers => mirrored(svg, feet, 1.0, |svg| {
            svg.path("M-6 -2Q18 0 28 14Q10 20 -8 12Z", &dark);
        }),
        Legs::Treads => {
            let (l, r) = (a.hips[0].0 - 16.0, a.hips[1].0 + 16.0);
            let y = a.ground - 6.0;
            let d = format!(
                "M{} {}H{}Q{} {} {} {}H{}Q{} {} {} {}Z",
                n(l),
                n(y),
                n(r),
                n(r + 12.0),
                n(y),
                n(r + 10.0),
                n(y + 18.0),
                n(l),
                n(l - 12.0),
                n(y + 18.0),
                n(l),
                n(y)
            );
            svg.path(&d, "#5d646c");
            let mut x = l + 4.0;
            while x < r {
                svg.circle(x, y + 9.0, 4.0, ROBO, false);
                x += 14.0;
            }
        }
    }
}
