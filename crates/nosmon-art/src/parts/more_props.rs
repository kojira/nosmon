//! Props for the rest, outing and help pictures (see `care_props`).

use crate::action::Action;
use crate::palette::{OUTLINE, STROKE};
use crate::parts::care_props::Place;
use crate::svg::{n, Svg};

pub fn back(svg: &mut Svg, action: Action, at: Place) {
    match action {
        Action::Rest => {
            // Night window and a big cushion under the body.
            svg.raw(r##"<rect x="0" y="0" width="256" height="256" fill="#eae6f7"/>"##);
            svg.circle(40.0, 44.0, 22.0, "#fff2b0", false);
            svg.circle(50.0, 38.0, 20.0, "#eae6f7", false);
            let w = at.half_w() + 30.0;
            let (cx, gy) = at.p(at.fit.cx, at.fit.ground);
            svg.ellipse(cx, gy + 6.0, w, 26.0, "#9db7f0", true);
            svg.ellipse(cx, gy - 2.0, w - 14.0, 12.0, "#b9cdf6", false);
            for x in [cx - w + 6.0, cx + w - 6.0] {
                svg.circle(x, gy + 4.0, 6.0, "#ffd23a", true);
            }
        }
        Action::Outing => {
            house(svg);
            pack(svg, at);
        }
        Action::Help => {
            for (x, y) in [(40.0, 60.0), (216.0, 70.0)] {
                svg.circle(x, y, 26.0, "#f1ecfa", false);
            }
        }
        _ => {}
    }
}

pub fn front(svg: &mut Svg, action: Action, at: Place) {
    match action {
        Action::Rest => rest_front(svg, at),
        Action::Outing => straps(svg, at),
        Action::Help => help_front(svg, at),
        _ => {}
    }
}

/// A sleep mask over the eyes (or a nightcap on an egg) and "zzz".
fn rest_front(svg: &mut Svg, at: Place) {
    let f = at.fit;
    let (hx, hy) = at.p(f.cx, f.top);
    if let Some((fx, fy, fs)) = f.face {
        // Tall enough to hide the biggest eye and its lash line.
        let (x, y) = at.p(fx, fy + 5.0 * fs);
        let w = 52.0 * fs * at.s;
        let h = 30.0 * fs * at.s;
        svg.raw(&format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#7f8fd8" stroke="{OUTLINE}" stroke-width="3"/>"##,
            n(x - w),
            n(y - h),
            n(w * 2.0),
            n(h * 2.0),
            n(h)
        ));
        for side in [-1.0f32, 1.0] {
            let ex = x + side * w * 0.5;
            let r = w * 0.28;
            svg.line_c(
                &format!(
                    "M{} {}Q{} {} {} {}",
                    n(ex - r),
                    n(y - 1.0),
                    n(ex),
                    n(y + r * 0.8),
                    n(ex + r),
                    n(y - 1.0)
                ),
                3.0,
                "#ffffff",
            );
        }
    } else {
        let d = format!(
            "M{} {}Q{} {} {} {}Q{} {} {} {}Z",
            n(hx - 34.0),
            n(hy + 22.0),
            n(hx - 6.0),
            n(hy - 40.0),
            n(hx + 46.0),
            n(hy - 22.0),
            n(hx + 8.0),
            n(hy - 6.0),
            n(hx + 34.0),
            n(hy + 22.0)
        );
        svg.path(&d, "#7f8fd8");
        svg.circle(hx + 46.0, hy - 22.0, 8.0, "#ffffff", true);
    }
    zzz(svg, hx + at.half_w() * 0.6 + 14.0, hy - 4.0);
}

/// Three Zs rising to the upper right, drawn as strokes.
fn zzz(svg: &mut Svg, x: f32, y: f32) {
    for (k, s) in [(0.0, 9.0), (1.0, 12.0), (2.0, 15.0)] {
        let (zx, zy) = (x + k * 22.0, y - k * 26.0);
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

/// A little house on the right with an open door and a path.
fn house(svg: &mut Svg) {
    svg.raw(r##"<rect x="0" y="0" width="256" height="256" fill="#e6f4ff"/>"##);
    svg.raw(r##"<rect x="0" y="214" width="256" height="42" fill="#bfe3a8"/>"##);
    svg.path("M150 214V112H246V214Z", "#ffe7c2");
    svg.path("M138 118L198 66L258 118Z", "#e46d6d");
    svg.path(
        "M178 214V150Q178 136 194 136Q210 136 210 150V214Z",
        "#a8744a",
    );
    svg.circle(203.0, 180.0, 3.5, "#ffd23a", false);
    svg.path("M222 132H240V150H222Z", "#bfe6ff");
    svg.ellipse(194.0, 222.0, 26.0, 6.0, "#e8dcc2", false);
    svg.ellipse(150.0, 236.0, 22.0, 6.0, "#e8dcc2", false);
}

/// Backpack box: (x, y, width, height) on the picture, behind the body
/// and sticking out on its right.
fn pack_box(at: Place) -> (f32, f32, f32, f32) {
    let f = at.fit;
    let w = at.half_w();
    let (cx, ty) = at.p(f.cx, f.torso_y);
    let (_, gy) = at.p(f.cx, f.ground);
    let h = ((gy - ty) * 1.3).clamp(34.0, 64.0);
    let pw = (w * 0.8).clamp(30.0, 52.0);
    (cx + w * 0.78, ty - h * 0.55, pw, h)
}

/// The backpack, drawn before the creature.
fn pack(svg: &mut Svg, at: Place) {
    let (px, py, pw, h) = pack_box(at);
    svg.raw(&format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="12" fill="#f2a23a" stroke="{OUTLINE}" stroke-width="3"/>"##,
        n(px),
        n(py),
        n(pw),
        n(h)
    ));
    let (fx, fw) = (px + pw * 0.45, pw * 0.5);
    svg.raw(&format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="6" fill="#f7c46c" stroke="{OUTLINE}" stroke-width="3"/>"##,
        n(fx),
        n(py + h * 0.5),
        n(fw),
        n(h * 0.34)
    ));
    svg.path(
        &crate::parts::shapes::star_d(fx + fw * 0.5, py + h * 0.26, 6.0),
        "#ffffff",
    );
}

/// A strap over the shoulder, in front of the creature.
fn straps(svg: &mut Svg, at: Place) {
    let (px, py, _, h) = pack_box(at);
    let (cx, _) = at.p(at.fit.cx, at.fit.torso_y);
    let strap = format!(
        "M{} {}Q{} {} {} {}",
        n(px + 4.0),
        n(py + 8.0),
        n(cx + at.half_w() * 0.1),
        n(py + h * 0.2),
        n(cx + at.half_w() * 0.15),
        n(py + h * 1.05)
    );
    svg.line_c(&strap, 4.5 + STROKE, OUTLINE);
    svg.line_c(&strap, 4.5, "#f2a23a");
}

/// Question marks over the head and wave lines on both sides.
fn help_front(svg: &mut Svg, at: Place) {
    let f = at.fit;
    let (hx, hy) = at.p(f.cx, f.top);
    let w = at.half_w();
    for (x, y, s) in [
        (hx + w * 0.5 + 18.0, hy - 6.0, 1.3),
        (hx - w * 0.5 - 14.0, hy + 6.0, 0.9),
    ] {
        question(svg, x, y.max(30.0), s);
    }
    let (cx, ty) = at.p(f.cx, f.torso_y);
    for side in [-1.0f32, 1.0] {
        for k in 0..2 {
            let x = cx + side * (w + 12.0 + k as f32 * 10.0);
            let r = 14.0 + k as f32 * 8.0;
            let d = format!(
                "M{} {}Q{} {} {} {}",
                n(x),
                n(ty - r),
                n(x + side * 8.0),
                n(ty),
                n(x),
                n(ty + r)
            );
            svg.line_c(&d, 4.0, "#7a5ab0");
        }
    }
}

/// A question mark drawn as a stroke and a dot (no fonts at render time).
fn question(svg: &mut Svg, x: f32, y: f32, s: f32) {
    let p = |dx: f32, dy: f32| format!("{} {}", n(x + dx * s), n(y + dy * s));
    let d = format!(
        "M{}Q{} {}Q{} {}Q{} {}V{}",
        p(-9.0, -12.0),
        p(-9.0, -26.0),
        p(0.0, -26.0),
        p(10.0, -26.0),
        p(10.0, -16.0),
        p(10.0, -9.0),
        p(0.0, -4.0),
        n(y + 4.0 * s)
    );
    svg.line_c(&d, 6.0 * s, "#7a5ab0");
    svg.circle(x, y + 14.0 * s, 3.5 * s, "#7a5ab0", false);
}
