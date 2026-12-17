//! Eyes (14). Drawn in face-local space: eye centres at (±EX, EY). Every kind
//! keeps its character but is painted as a big, cute eye (see [`eye_paint`]).

use crate::genome::Eyes;
use crate::palette::Palette;
use crate::parts::eye_paint::{cute_eye, iris_defs, smile_eye, EyeStyle, Lid, W};
use crate::parts::shapes::{heart_d, star_d, swirl_d};
use crate::svg::{n, Svg};

pub const EX: f32 = 24.0;
pub const EY: f32 = -3.0;

/// Base eye half-size (rx, ry): a tall egg.
const RX: f32 = 8.5;
const RY: f32 = 12.0;

pub fn draw(svg: &mut Svg, eyes: Eyes, pal: &Palette) {
    iris_defs(svg, pal);
    if eyes == Eyes::Cyclops {
        let style = EyeStyle {
            lash: true,
            ..EyeStyle::default()
        };
        cute_eye(svg, 0.0, EY - 3.0, 13.5, 16.5, 0.0, style, None);
        return;
    }
    for side in [-1.0f32, 1.0] {
        one(svg, eyes, side * EX, EY, side, pal);
    }
}

/// Draws `f` rotated by `deg` around (x, y).
fn tilted(svg: &mut Svg, x: f32, y: f32, deg: f32, f: impl FnOnce(&mut Svg)) {
    svg.open_group(&format!("rotate({} {} {})", n(deg), n(x), n(y)));
    f(svg);
    svg.close_group();
}

fn one(svg: &mut Svg, eyes: Eyes, x: f32, y: f32, side: f32, pal: &Palette) {
    let plain = EyeStyle::default();
    let lash = EyeStyle {
        lash: true,
        ..plain
    };
    match eyes {
        Eyes::Normal => cute_eye(svg, x, y, RX, RY, side, plain, None),
        Eyes::Round => cute_eye(svg, x, y, 10.0, 12.5, side, plain, None),
        Eyes::Wide => cute_eye(svg, x, y, 10.5, 14.5, side, lash, None),
        Eyes::Narrow => smile_eye(svg, x, y + 2.0, false),
        Eyes::Closed => smile_eye(svg, x, y + 2.0, true),
        Eyes::Sharp => {
            let style = EyeStyle {
                lash: true,
                flick: true,
                ..plain
            };
            tilted(svg, x, y, -side * 10.0, |svg| {
                cute_eye(svg, x, y, 9.5, 12.0, side, style, None)
            });
        }
        Eyes::Droopy => tilted(svg, x, y, side * 9.0, |svg| {
            cute_eye(svg, x, y + 1.0, 10.0, 11.5, side, plain, None)
        }),
        Eyes::Jito => {
            let lid = Lid {
                cover: 0.3,
                bow: -0.3,
                skin: pal.body,
            };
            cute_eye(svg, x, y + 1.0, 9.5, 12.0, side, plain, Some(lid));
        }
        Eyes::Half => {
            let lid = Lid {
                cover: 0.2,
                bow: -0.36,
                skin: pal.body,
            };
            cute_eye(svg, x, y + 1.0, 9.0, 12.0, side, lash, Some(lid));
        }
        Eyes::Sparkle => {
            let style = EyeStyle {
                lash: true,
                star: true,
                ..plain
            };
            cute_eye(svg, x, y, 10.0, 13.0, side, style, None);
        }
        Eyes::Heart => {
            let d = heart_d(x, y + 1.0, 11.0);
            svg.fill(&d, "#ef5b83");
            svg.line(&d, 3.0);
            svg.ellipse(x - 5.0, y - 3.5, 3.2, 2.4, W, false);
            svg.circle(x + 3.5, y + 3.5, 1.4, W, false);
        }
        Eyes::Star => {
            let d = star_d(x, y + 1.0, 13.0);
            svg.fill(&d, "#ffc93a");
            svg.line(&d, 3.0);
            svg.ellipse(x - 2.5, y - 1.5, 2.6, 2.0, W, false);
            svg.circle(x + 2.5, y + 4.0, 1.2, W, false);
        }
        Eyes::Swirl => {
            svg.ellipse(x, y, 10.5, 12.5, W, true);
            svg.circle(x, y + 0.5, 7.5, "#e6defa", false);
            svg.line_c(&swirl_d(x, y + 0.5, 7.0), 2.5, "#7a6ba8");
            svg.ellipse(x - 4.0, y - 5.5, 2.6, 2.0, W, false);
        }
        Eyes::Cyclops => unreachable!("handled in draw"),
    }
}
