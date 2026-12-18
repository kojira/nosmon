//! Portraits: a generated picture of one creature (a transparent square
//! PNG from [`crate::portrait_clean`]) used instead of the drawn creature.
//! [`portrait_svg`] puts it into the creature canvas as a data URI
//! `<image>`, and [`portrait_fit`] measures where its body is, so the
//! action pictures can place props around it.

use base64::Engine as _;
use resvg::tiny_skia::Pixmap;

use crate::action::{compose, Action, Props};
use crate::parts::care_props::Place;
use crate::render::{BodyFit, VIEW};
use crate::svg::{n, Svg};

/// Left and top of the portrait square in the creature canvas.
const SQUARE_X: f32 = 16.0;
const SQUARE_Y: f32 = -12.0;
/// Side of the portrait square in the creature canvas.
const SQUARE: f32 = VIEW - 2.0 * SQUARE_X;
/// Alpha at or above this counts as the body when measuring.
const SOLID: u8 = 96;

/// A full creature SVG (like [`crate::render_svg`]) showing `png`.
pub fn portrait_svg(png: &[u8]) -> String {
    let data = base64::engine::general_purpose::STANDARD.encode(png);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 {v} {v}" width="{v}" height="{v}"><image x="{x}" y="{y}" width="{s}" height="{s}" preserveAspectRatio="xMidYMid meet" href="data:image/png;base64,{data}"/></svg>"#,
        v = n(VIEW),
        x = n(SQUARE_X),
        y = n(SQUARE_Y),
        s = n(SQUARE),
    )
}

/// Where the body of the portrait `png` is in the creature canvas of
/// [`portrait_svg`]. `None` when `png` is not a PNG or has no body.
/// A portrait has no known face (`face` is `None`).
pub fn portrait_fit(png: &[u8]) -> Option<BodyFit> {
    let p = Pixmap::decode_png(png).ok()?;
    let (w, h) = (p.width() as usize, p.height() as usize);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for (i, px) in p.pixels().iter().enumerate() {
        if px.alpha() >= SOLID {
            let (x, y) = (i % w, i / w);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
    }
    if x1 < x0 || y1 < y0 {
        return None;
    }
    let sx = SQUARE / w as f32;
    let sy = SQUARE / h as f32;
    let left = SQUARE_X + x0 as f32 * sx;
    let right = SQUARE_X + (x1 + 1) as f32 * sx;
    let top = SQUARE_Y + y0 as f32 * sy;
    let ground = SQUARE_Y + (y1 + 1) as f32 * sy;
    let tall = ground - top;
    Some(BodyFit {
        cx: (left + right) / 2.0,
        water_y: top + tall * 0.62,
        half_w: (right - left) / 2.0,
        top,
        torso_y: top + tall * 0.6,
        ground,
        face: None,
    })
}

/// A portrait doing `action`: the same props as [`crate::render_action_svg`]
/// around it, but none over its face. `None` when `png` has no body.
pub fn render_portrait_action_svg(png: &[u8], action: Action) -> Option<String> {
    let fit = portrait_fit(png)?;
    Some(compose(&portrait_svg(png), fit, action, Props::OffFace))
}

/// Resting without a sleep mask: only "zzz" beside the head (the cushion
/// is drawn behind as usual).
pub(crate) fn rest_front(svg: &mut Svg, at: Place) {
    let f = at.fit;
    let (hx, hy) = at.p(f.cx, f.top);
    let x = (hx + at.half_w() * 0.6 + 14.0).min(VIEW - 70.0);
    for (k, s) in [(0.0, 9.0), (1.0, 12.0), (2.0, 15.0)] {
        let (zx, zy) = (x + k * 22.0, (hy + 20.0).max(70.0) - k * 26.0);
        let d = format!(
            "M{} {}H{}L{} {}H{}",
            n(zx - s),
            n(zy - s),
            n(zx + s),
            n(zx - s),
            n(zy + s),
            n(zx + s)
        );
        svg.line_c(&d, 5.0, "#5a5fb8");
    }
}
