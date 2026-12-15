//! Eyes (14). Drawn in face-local space: eye centres at (±EX, EY).

use crate::genome::Eyes;
use crate::palette::OUTLINE;
use crate::parts::shapes::{heart_d, star_d, swirl_d};
use crate::svg::{n, Svg};

pub const EX: f32 = 22.0;
pub const EY: f32 = -6.0;
const W: &str = "#ffffff";

fn highlight(svg: &mut Svg, x: f32, y: f32, r: f32) {
    svg.circle(x - r * 0.9, y - r * 1.0, r * 0.55, W, false);
    svg.circle(x + r * 0.6, y + r * 0.6, r * 0.25, W, false);
}

/// Solid pupil with highlight; the standard cute eye.
fn dot_eye(svg: &mut Svg, x: f32, y: f32, rx: f32, ry: f32) {
    svg.ellipse(x, y, rx, ry, OUTLINE, false);
    highlight(svg, x, y, rx.min(ry));
}

pub fn draw(svg: &mut Svg, eyes: Eyes) {
    if eyes == Eyes::Cyclops {
        svg.ellipse(0.0, EY - 2.0, 18.0, 18.0, W, true);
        dot_eye(svg, 0.0, EY, 9.0, 10.0);
        return;
    }
    for side in [-1.0f32, 1.0] {
        one(svg, eyes, side * EX, EY, side);
    }
}

fn one(svg: &mut Svg, eyes: Eyes, x: f32, y: f32, side: f32) {
    match eyes {
        Eyes::Wide => {
            svg.ellipse(x, y, 11.0, 13.0, W, true);
            dot_eye(svg, x, y + 2.0, 7.0, 8.5);
        }
        Eyes::Normal => dot_eye(svg, x, y, 6.5, 8.0),
        Eyes::Narrow => {
            svg.ellipse(x, y, 7.0, 3.6, OUTLINE, false);
            svg.circle(x - 2.5, y - 1.0, 1.3, W, false);
        }
        Eyes::Closed => svg.line(&format!("M{} {}q8 7 16 0", n(x - 8.0), n(y)), 4.0),
        Eyes::Sharp => {
            let d = format!(
                "M{} {}L{} {}Q{} {} {} {}Z",
                n(x - 9.0 * side),
                n(y - 6.0),
                n(x + 9.0 * side),
                n(y + 1.0),
                n(x),
                n(y + 10.0),
                n(x - 9.0 * side),
                n(y - 6.0)
            );
            svg.fill(&d, OUTLINE);
            svg.circle(x - 1.0, y + 1.0, 1.8, W, false);
        }
        Eyes::Droopy => {
            let d = format!(
                "M{} {}Q{} {} {} {}Q{} {} {} {}Z",
                n(x - 8.0 * side),
                n(y - 4.0),
                n(x + 6.0 * side),
                n(y - 6.0),
                n(x + 9.0 * side),
                n(y + 6.0),
                n(x - 2.0 * side),
                n(y + 10.0),
                n(x - 8.0 * side),
                n(y - 4.0)
            );
            svg.fill(&d, OUTLINE);
            svg.circle(x - 2.0, y - 1.0, 2.2, W, false);
        }
        Eyes::Round => {
            svg.circle(x, y, 10.0, OUTLINE, false);
            highlight(svg, x, y, 8.0);
        }
        Eyes::Sparkle => {
            svg.ellipse(x, y, 9.0, 11.0, OUTLINE, false);
            svg.fill(&star_d(x - 2.5, y - 3.0, 5.0), W);
            svg.circle(x + 3.5, y + 4.5, 1.8, W, false);
        }
        Eyes::Jito => {
            svg.ellipse(x, y + 2.0, 9.0, 6.0, W, true);
            svg.circle(x, y + 3.0, 3.5, OUTLINE, false);
            svg.line(
                &format!("M{} {}H{}", n(x - 10.0), n(y - 1.0), n(x + 10.0)),
                4.0,
            );
        }
        Eyes::Half => {
            let d = format!(
                "M{} {}A8 8 0 0 0 {} {}Z",
                n(x - 8.0),
                n(y),
                n(x + 8.0),
                n(y)
            );
            svg.fill(&d, OUTLINE);
            svg.line(&format!("M{} {}H{}", n(x - 10.0), n(y), n(x + 10.0)), 4.0);
            svg.circle(x - 3.0, y + 3.0, 1.6, W, false);
        }
        Eyes::Heart => {
            svg.fill(&heart_d(x, y, 8.0), "#e2456b");
            svg.line(&heart_d(x, y, 8.0), 2.5);
            svg.circle(x - 3.5, y - 3.5, 2.0, W, false);
        }
        Eyes::Star => {
            svg.fill(&star_d(x, y, 10.0), "#f5c330");
            svg.line(&star_d(x, y, 10.0), 2.5);
            svg.circle(x - 2.0, y - 2.0, 1.6, W, false);
        }
        Eyes::Swirl => {
            svg.circle(x, y, 10.0, W, true);
            svg.line(&swirl_d(x, y, 8.0), 2.5);
        }
        Eyes::Cyclops => unreachable!("handled in draw"),
    }
}
