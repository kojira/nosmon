//! Ears (12). Each ear is drawn in an ear-local frame whose origin sits on
//! the head outline and whose -y axis points away from the head.

use crate::genome::Ears;
use crate::palette::Palette;
use crate::parts::anchors::Anchors;
use crate::svg::{n, Svg};

const INNER: &str = "#ffb3c4";

/// Angle from straight up where each ear is seated, and whether the ear is
/// drawn in front of the body (hanging ears) rather than behind it.
fn seat(ears: Ears) -> (f32, bool) {
    match ears {
        Ears::None => (0.0, false),
        Ears::Rabbit => (22.0, false),
        Ears::LopRabbit => (52.0, true),
        Ears::Cat | Ears::Fox => (38.0, false),
        Ears::Bear | Ears::Mouse => (44.0, false),
        Ears::Dog => (40.0, false),
        Ears::FloppyDog => (58.0, true),
        Ears::Horns => (30.0, false),
        Ears::Antennae => (18.0, false),
        Ears::Fins => (78.0, false),
    }
}

/// Draws the ears that go behind the body.
pub fn draw_back(svg: &mut Svg, ears: Ears, a: &Anchors, pal: &Palette) {
    if !seat(ears).1 {
        draw(svg, ears, a, pal);
    }
}

/// Draws the ears that hang in front of the body.
pub fn draw_front(svg: &mut Svg, ears: Ears, a: &Anchors, pal: &Palette) {
    if seat(ears).1 {
        draw(svg, ears, a, pal);
    }
}

fn draw(svg: &mut Svg, ears: Ears, a: &Anchors, pal: &Palette) {
    if ears == Ears::None {
        return;
    }
    let (deg, _) = seat(ears);
    let s = a.face_scale;
    for side in [-1.0f32, 1.0] {
        let (x, y) = a.head_point(side * deg);
        // Hanging ears do not rotate with the seat angle.
        let rot = if seat(ears).1 {
            side * 20.0
        } else {
            side * deg * 0.8
        };
        let mirror = if side < 0.0 { " scale(-1 1)" } else { "" };
        svg.open_group(&format!(
            "translate({} {}) rotate({}) scale({}){mirror}",
            n(x),
            n(y),
            n(rot),
            n(s)
        ));
        one(svg, ears, pal);
        svg.close_group();
    }
}

/// One right-side ear in ear-local space (origin on head edge, up = -y).
fn one(svg: &mut Svg, ears: Ears, pal: &Palette) {
    let body = pal.body.hex();
    let dark = pal.body.darken(0.25).hex();
    match ears {
        Ears::None => {}
        Ears::Rabbit => {
            svg.path("M-11 10C-16 -30 -10 -62 0 -62C10 -62 16 -30 11 10Z", &body);
            svg.fill("M-5 2C-8 -26 -5 -50 0 -50C5 -50 8 -26 5 2Z", INNER);
        }
        Ears::LopRabbit => {
            svg.path(
                "M-8 -6C6 -12 18 0 20 24C22 50 12 64 4 62C-6 60 -8 30 -10 4Z",
                &body,
            );
            svg.fill(
                "M-2 2C6 0 12 14 13 28C14 46 9 54 5 52C0 48 -1 26 -2 2Z",
                INNER,
            );
        }
        Ears::Cat => {
            svg.path("M-16 8L-4 -34L16 6Z", &body);
            svg.fill("M-9 2L-3 -20L7 1Z", INNER);
        }
        Ears::Fox => {
            svg.path("M-16 8Q-12 -24 0 -46Q12 -24 16 8Z", &body);
            svg.fill("M-7 2Q-5 -16 0 -30Q5 -16 7 2Z", "#fff6ec");
            svg.fill("M-5.5 -30Q0 -46 5.5 -30Q0 -38 -5.5 -30Z", &dark);
        }
        Ears::Bear => {
            svg.circle(0.0, -4.0, 16.0, &body, true);
            svg.circle(0.0, -4.0, 8.0, INNER, false);
        }
        Ears::Dog => {
            svg.path("M-14 8Q-18 -18 -4 -34Q10 -26 16 6Z", &dark);
        }
        Ears::FloppyDog => {
            svg.path(
                "M-12 -4Q8 -14 18 8Q24 36 10 50Q-2 54 -6 36Q-10 16 -12 -4Z",
                &dark,
            );
        }
        Ears::Mouse => {
            svg.circle(0.0, -10.0, 22.0, &body, true);
            svg.circle(0.0, -10.0, 13.0, INNER, false);
        }
        Ears::Horns => {
            svg.path("M-9 8Q-12 -16 4 -36Q0 -14 9 8Z", "#f4ead0");
            svg.line_c("M-8 -6L4 -2M-6 -16L3 -13", 2.5, "#c9b98f");
        }
        Ears::Antennae => {
            svg.line("M0 6Q-6 -18 6 -36", 4.0);
            svg.circle(6.0, -38.0, 7.0, &pal.pattern.hex(), true);
        }
        Ears::Fins => {
            svg.path(
                "M-6 14Q10 -10 30 -26Q22 0 30 18Q14 14 -6 14Z",
                &pal.pattern.hex(),
            );
            svg.line("M4 10L22 -12M8 14L26 6", 2.5);
        }
    }
}
