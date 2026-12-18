//! Bowls and snacks for eating pictures. Drawn in canvas coordinates on the
//! right of a creature placed by `action::placement`.

use crate::action::Food;
use crate::palette::OUTLINE;
use crate::parts::shapes::{bolt_d, heart_d, star_d};
use crate::svg::{n, Svg};

/// Bowl centre on the canvas.
const BX: f32 = 206.0;
const BY: f32 = 214.0;

/// A bowl with the food group on top.
pub fn bowl(svg: &mut Svg, food: Food) {
    svg.ellipse(BX, BY + 20.0, 50.0, 8.0, "#00000022", false);
    svg.open_group(&format!("translate({} {}) scale(1.35)", n(BX), n(BY)));
    svg.open_group("translate(0 -14)");
    food_pile(svg, food);
    svg.close_group();
    // Bowl in front of the pile.
    svg.path("M-34 -12H34Q32 14 0 16Q-32 14 -34 -12Z", "#f4f1ea");
    svg.line_c("M-24 -2H24", 4.0, "#e46d6d");
    svg.close_group();
}

/// Food on top of the bowl, around a local origin at the bowl rim.
fn food_pile(svg: &mut Svg, food: Food) {
    match food {
        Food::Plain => {
            svg.path("M-28 2Q-22 -22 0 -24Q22 -22 28 2Z", "#ffffff");
            for (x, y) in [(-12.0, -8.0), (4.0, -14.0), (14.0, -4.0)] {
                svg.ellipse(x, y, 3.0, 2.0, "#e8e2d4", false);
            }
        }
        Food::Vegetable => {
            svg.circle(-10.0, -10.0, 13.0, "#e8473f", true);
            svg.line("M-10 -22L-7 -30", 3.0);
            svg.path("M-7 -26Q2 -32 6 -26Q-2 -22 -7 -26Z", "#6cc35a");
            svg.path("M6 4L22 -22L28 -18Z", "#f28c28");
            svg.line_c("M24 -22Q26 -32 32 -33M25 -20Q33 -25 37 -21", 3.0, "#4c9a3a");
        }
        Food::Fish => {
            svg.path("M-26 -10Q-6 -28 14 -10Q-6 8 -26 -10Z", "#7fb6e8");
            svg.path("M12 -10L28 -22L26 2Z", "#7fb6e8");
            svg.circle(-16.0, -12.0, 2.5, OUTLINE, false);
        }
        Food::Spicy => {
            svg.path("M-26 2Q-22 -16 0 -18Q22 -16 26 2Z", "#d9862a");
            svg.path("M-8 -16Q8 -34 22 -24Q10 -20 -8 -16Z", "#e8302a");
            svg.line_c(
                "M-14 -26Q-10 -34 -14 -40M-4 -28Q0 -36 -4 -42",
                2.5,
                "#c9c0c0",
            );
        }
        Food::Battery => {
            svg.path("M-12 -34H12V2H-12Z", "#5a6474");
            svg.path("M-12 -34H12V-20H-12Z", "#f2c230");
            svg.path("M-4 -40H4V-34H-4Z", "#c9cfd8");
            svg.path(&bolt_d(0.0, -12.0, 16.0), "#f6cf2a");
        }
        Food::Stone => {
            svg.path("M-26 2Q-28 -14 -14 -18Q-2 -20 0 -6Q2 2 -26 2Z", "#9c8a76");
            svg.path("M-2 2Q-2 -22 14 -22Q28 -18 26 2Z", "#b7a690");
            svg.circle(10.0, -26.0, 6.0, "#8a7a68", true);
        }
        Food::Bug => {
            svg.ellipse(0.0, -10.0, 14.0, 10.0, "#6c9a3a", true);
            svg.line("M0 -20V0", 2.5);
            svg.circle(-14.0, -14.0, 6.0, OUTLINE, false);
            svg.line("M-18 -18L-24 -26M-12 -20L-14 -28", 2.0);
        }
        Food::Ice => {
            svg.path("M-22 2L-14 -22H14L22 2Z", "#d6f0ff");
            svg.circle(0.0, -26.0, 14.0, "#ffd0e4", true);
            svg.circle(-4.0, -30.0, 3.0, "#ffffff", false);
        }
        Food::Honey => {
            svg.path("M-16 2V-24Q-16 -30 -10 -30H10Q16 -30 16 -24V2Z", "#f6b52a");
            svg.path("M-18 -30H18V-36H-18Z", "#a8743a");
            svg.circle(-4.0, -14.0, 4.0, "#ffe7a0", false);
        }
        Food::Mushroom => {
            svg.path("M-6 2V-14H6V2Z", "#f4ead8");
            svg.path("M-24 -12Q-22 -36 0 -36Q22 -36 24 -12Z", "#7a4fa0");
            for (x, y) in [(-12.0, -22.0), (6.0, -28.0), (14.0, -18.0)] {
                svg.circle(x, y, 3.5, "#ffffff", false);
            }
        }
        Food::Fluffy => {
            svg.line("M0 2V-14", 3.0);
            for (x, y, r) in [
                (-10.0, -24.0, 12.0),
                (10.0, -24.0, 12.0),
                (0.0, -34.0, 12.0),
            ] {
                svg.circle(x, y, r, "#ffd6ec", true);
            }
        }
        Food::Rice => {
            svg.path("M-26 2Q-26 -20 -12 -22Q2 -20 2 2Z", "#e8b35a");
            svg.path("M-4 2L10 -30L26 2Z", "#ffffff");
            svg.path("M4 2V-10H16V2Z", "#2f3a2f");
        }
        Food::Unknown => {
            svg.path("M-24 2Q-20 -20 0 -22Q20 -20 24 2Z", "#d8c8f0");
            // A question mark drawn as strokes (no fonts at render time).
            svg.line_c(
                "M-8 -42Q-8 -54 0 -54Q9 -54 9 -46Q9 -40 0 -36V-30",
                5.0,
                "#7a5ab0",
            );
            svg.circle(0.0, -22.0, 3.0, "#7a5ab0", false);
        }
    }
}

/// A wrapped candy and a little cookie, with a heart: a treat.
pub fn snack(svg: &mut Svg) {
    let (x, y) = (200.0, 206.0);
    svg.ellipse(x, y + 30.0, 44.0, 7.0, "#00000022", false);
    svg.open_group(&format!("translate({} {}) scale(1.35)", n(x), n(y)));
    svg.circle(-6.0, 10.0, 14.0, "#d9a066", true);
    for (cx, cy) in [(-10.0, 6.0), (-2.0, 14.0), (-4.0, 4.0)] {
        svg.circle(cx, cy, 2.2, "#6b4226", false);
    }
    svg.path("M4 -16L-8 -24L-8 -8Z", "#ff8fb8");
    svg.path("M28 -16L40 -24L40 -8Z", "#ff8fb8");
    svg.ellipse(16.0, -16.0, 13.0, 10.0, "#ff5c93", true);
    svg.path(&star_d(16.0, -16.0, 5.0), "#ffffff");
    svg.close_group();
    svg.path(&heart_d(226.0, 132.0, 11.0), "#ff6b8b");
}
