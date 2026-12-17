//! Props for the warming, toilet, rest, outing and help pictures. The
//! creature is placed by [`placement`] from its [`BodyFit`], so props that
//! touch the body (blanket, backpack, sleep mask) follow its size.

use crate::action::Action;
use crate::parts::more_props;
use crate::parts::shapes::{heart_d, star_d};
use crate::render::BodyFit;
use crate::svg::{n, Svg};

/// Where the shrunk creature went: canvas = (x, y) + creature point * s.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub s: f32,
    pub fit: BodyFit,
}

impl Place {
    /// A point of the creature's own canvas on the picture.
    pub fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.s, self.y + y * self.s)
    }

    /// Body half-width on the picture.
    pub fn half_w(&self) -> f32 {
        self.fit.half_w * self.s
    }
}

/// Largest scale for the creature (the same as eating and play pictures).
const MAX_SCALE: f32 = 0.72;

/// (x, y, scale) standing the body on `ground` with its centre at `cx`,
/// shrunk so it is at most `half` wide on each side and fits under y 24.
pub fn stand(fit: BodyFit, cx: f32, ground: f32, half: f32) -> (f32, f32, f32) {
    let tall = (fit.ground - fit.top + 24.0).max(1.0);
    let s = MAX_SCALE
        .min(half / fit.half_w.max(1.0))
        .min((ground - 24.0) / tall);
    (cx - fit.cx * s, ground - fit.ground * s, s)
}

pub fn placement(action: Action, fit: BodyFit) -> (f32, f32, f32) {
    match action {
        Action::Warm => stand(fit, 128.0, 206.0, 78.0),
        Action::Toilet => stand(fit, 92.0, 222.0, 72.0),
        Action::Rest => stand(fit, 128.0, 208.0, 86.0),
        Action::Outing => stand(fit, 96.0, 222.0, 72.0),
        _ => stand(fit, 128.0, 222.0, 84.0),
    }
}

pub fn back(svg: &mut Svg, action: Action, at: Place) {
    match action {
        Action::Warm => {
            svg.circle(128.0, 140.0, 112.0, "#ffe9cc", false);
            svg.circle(128.0, 140.0, 84.0, "#fff3e0", false);
            svg.ellipse(128.0, 214.0, 104.0, 22.0, "#e8b98a", true);
            svg.ellipse(128.0, 210.0, 88.0, 14.0, "#f4d3a8", false);
        }
        Action::Toilet => potty_back(svg),
        Action::Rest | Action::Outing | Action::Help => more_props::back(svg, action, at),
        _ => {}
    }
}

pub fn front(svg: &mut Svg, action: Action, at: Place) {
    match action {
        Action::Warm => warm_front(svg, at),
        Action::Toilet => toilet_front(svg, at),
        Action::Rest | Action::Outing | Action::Help => more_props::front(svg, action, at),
        _ => {}
    }
}

/// A quilt over the lower body, a hot-water bottle and hearts.
fn warm_front(svg: &mut Svg, at: Place) {
    let f = at.fit;
    let (cx, ty) = at.p(f.cx, f.torso_y + (f.ground - f.torso_y) * 0.2);
    let (_, gy) = at.p(f.cx, f.ground);
    let w = at.half_w() + 18.0;
    let (l, r) = (cx - w, cx + w);
    let quilt = format!(
        "M{l} {t}Q{a} {u} {cx} {t}Q{b} {u} {r} {t}L{r2} {g}Q{cx} {g2} {l2} {g}Z",
        l = n(l),
        r = n(r),
        t = n(ty),
        u = n(ty - 10.0),
        a = n((l + cx) / 2.0),
        b = n((r + cx) / 2.0),
        cx = n(cx),
        r2 = n(r + 6.0),
        l2 = n(l - 6.0),
        g = n(gy + 6.0),
        g2 = n(gy + 16.0)
    );
    svg.path(&quilt, "#f6a5b8");
    svg.raw(&format!(
        r#"<clipPath id="quilt"><path d="{quilt}"/></clipPath><g clip-path="url(#quilt)">"#
    ));
    for k in 0..6 {
        let x = l + k as f32 * w / 3.0;
        svg.line_c(
            &format!("M{} {}V{}", n(x), n(ty - 12.0), n(gy + 20.0)),
            4.0,
            "#fcd3dd",
        );
    }
    let mid = (ty + gy) / 2.0;
    svg.line_c(&format!("M{} {}H{}", n(l), n(mid), n(r)), 4.0, "#fcd3dd");
    svg.raw("</g>");
    svg.line_c(
        &format!(
            "M{} {}Q{} {} {} {}",
            n(l + 6.0),
            n(ty + 6.0),
            n(cx),
            n(ty - 2.0),
            n(r - 6.0),
            n(ty + 6.0)
        ),
        3.0,
        "#ffffffa0",
    );
    // Hot-water bottle leaning on the side.
    let (bx, by) = (r.min(212.0) + 14.0, gy - 22.0);
    svg.open_group(&format!("translate({} {}) rotate(14)", n(bx), n(by)));
    svg.path("M-7 -36H7V-28H-7Z", "#c9cfd8");
    svg.path(
        "M-20 -28Q-20 -32 -14 -32H14Q20 -32 20 -28V18Q20 26 12 26H-12Q-20 26 -20 18Z",
        "#ff8a5c",
    );
    for y in [-14.0, -2.0, 10.0] {
        svg.line_c(&format!("M-13 {}H13", n(y)), 3.0, "#ffb38f");
    }
    svg.close_group();
    for (x, y, s) in [
        (52.0, 62.0, 9.0),
        (206.0, 52.0, 11.0),
        (34.0, 112.0, 7.0),
        (226.0, 104.0, 7.0),
    ] {
        svg.path(&heart_d(x, y, s), "#ff7a9c");
    }
    steam(svg, bx - 4.0, by - 46.0);
}

fn steam(svg: &mut Svg, x: f32, y: f32) {
    for dx in [-6.0, 6.0] {
        let x = x + dx;
        svg.line_c(
            &format!(
                "M{} {}Q{} {} {} {}Q{} {} {} {}",
                n(x),
                n(y),
                n(x - 5.0),
                n(y - 7.0),
                n(x),
                n(y - 14.0),
                n(x + 5.0),
                n(y - 21.0),
                n(x),
                n(y - 28.0)
            ),
            3.0,
            "#ffb38f",
        );
    }
}

const POTTY: &str = "#ffffff";
const POTTY_LID: &str = "#9fd3f0";
const POTTY_SHADE: &str = "#dceef8";

/// The potty's backrest, behind the creature.
fn potty_back(svg: &mut Svg) {
    svg.ellipse(200.0, 236.0, 46.0, 8.0, "#00000022", false);
    svg.path("M176 196Q172 140 200 136Q228 140 224 196Z", POTTY_LID);
    svg.ellipse(200.0, 154.0, 12.0, 8.0, "#ffffff80", false);
}

/// Seat and bowl of the potty, a paper roll, sparkles and a fresh breeze.
fn toilet_front(svg: &mut Svg, at: Place) {
    svg.path("M166 200H234Q232 234 200 236Q168 234 166 200Z", POTTY);
    svg.line_c("M176 214Q200 222 224 214", 3.0, POTTY_SHADE);
    svg.ellipse(200.0, 198.0, 38.0, 10.0, POTTY_LID, true);
    svg.ellipse(200.0, 198.0, 24.0, 5.0, POTTY_SHADE, false);
    // Paper roll.
    svg.path("M236 222V200H254V222Z", "#ffffff");
    svg.ellipse(245.0, 200.0, 9.0, 4.0, "#f2ede4", true);
    svg.line_c("M240 222Q244 234 252 236", 4.0, "#ffffff");
    // Sparkles round the head and the body.
    let f = at.fit;
    let (hx, hy) = at.p(f.cx, f.top);
    let w = at.half_w();
    for (x, y, r) in [
        (hx - w - 10.0, hy + 14.0, 11.0),
        (hx + w + 6.0, hy + 4.0, 9.0),
        (hx - w * 0.4, hy - 12.0, 7.0),
        (hx + w + 14.0, hy + 46.0, 6.0),
    ] {
        sparkle(svg, x, y, r);
    }
    svg.path(&star_d(hx - w - 4.0, hy + 60.0, 6.0), "#ffd23a");
    for (dy, len) in [(70.0, 22.0), (86.0, 30.0)] {
        let x = hx - w - 8.0;
        svg.line_c(
            &format!("M{} {}H{}", n(x), n(hy + dy), n(x - len)),
            4.0,
            "#bfe6ff",
        );
    }
}

/// A four-pointed twinkle.
pub fn sparkle(svg: &mut Svg, x: f32, y: f32, r: f32) {
    let q = r * 0.28;
    let d = format!(
        "M{x} {t}Q{xq} {yq} {rr} {y}Q{xq} {yq2} {x} {b}Q{xq2} {yq2} {l} {y}Q{xq2} {yq} {x} {t}Z",
        x = n(x),
        y = n(y),
        t = n(y - r),
        b = n(y + r),
        l = n(x - r),
        rr = n(x + r),
        xq = n(x + q),
        xq2 = n(x - q),
        yq = n(y - q),
        yq2 = n(y + q)
    );
    svg.fill(&d, "#ffd23a");
}
