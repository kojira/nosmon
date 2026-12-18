//! Body patterns (10). Each pattern is a few large marks in a deeper shade
//! of the body colour, placed on the flanks, the belly or the top of the
//! head, never around the face. Clipped to the body outline by the caller.

use crate::genome::Pattern;
use crate::palette::Palette;
use crate::parts::anchors::{Anchors, Pt};
use crate::parts::shapes::{heart_d, star_d, swirl_d};
use crate::svg::{ellipse_d, n, Svg};

/// Point on one flank: `side` -1 = left, 1 = right; `k` runs from the torso
/// centre (0) down to the torso bottom (1).
fn flank(a: &Anchors, side: f32, k: f32) -> Pt {
    let (cx, ty) = a.torso_c;
    (cx + side * a.half_w * 0.76, ty + (a.torso_bottom - ty) * k)
}

/// Whether a mark of radius `r` at `p` stays clear of the face.
fn clear_of_face(a: &Anchors, p: Pt, r: f32) -> bool {
    let fx = (p.0 - a.face.0) / (48.0 * a.face_scale + r);
    let fy = (p.1 - a.face.1) / (36.0 * a.face_scale + r);
    fx * fx + fy * fy > 1.0
}

/// Belly region: the belly patch, or the lower middle of a larva.
fn belly_region(a: &Anchors) -> (Pt, Pt) {
    a.belly.unwrap_or_else(|| {
        let h = a.torso_bottom - a.torso_c.1;
        (
            (a.torso_c.0, a.torso_bottom - h * 0.3),
            (a.half_w * 0.5, h * 0.4),
        )
    })
}

/// `key` makes clip ids unique when a body has several paths.
pub fn draw(svg: &mut Svg, p: Pattern, a: &Anchors, pal: &Palette, key: usize) {
    let ink = pal.pattern.hex();
    let ink = ink.as_str();
    let mark = |svg: &mut Svg, side: f32, k: f32, r: f32, f: &dyn Fn(&mut Svg, Pt)| {
        let pt = flank(a, side, k);
        if clear_of_face(a, pt, r) {
            f(svg, pt);
        }
    };
    match p {
        Pattern::None => {}
        Pattern::Patches => {
            let r = a.half_w * 0.3;
            mark(svg, -1.0, 0.35, r, &|s, (x, y)| {
                s.fill(&ellipse_d(x, y, r, r * 1.15), ink)
            });
            mark(svg, 1.0, 0.6, r * 0.75, &|s, (x, y)| {
                s.fill(&ellipse_d(x, y, r * 0.75, r * 0.85), ink)
            });
        }
        Pattern::Stripes => head_stripes(svg, a, ink),
        Pattern::Dots => {
            for (side, k, r) in [(-1.0, 0.2, 7.0), (-1.0, 0.62, 5.5), (1.0, 0.42, 7.0)] {
                mark(svg, side, k, r, &|s, (x, y)| s.circle(x, y, r, ink, false));
            }
        }
        Pattern::Hearts => {
            for side in [-1.0, 1.0] {
                mark(svg, side, 0.42, 9.0, &|s, (x, y)| {
                    s.fill(&heart_d(x, y, 8.0), ink)
                });
            }
        }
        Pattern::Stars => {
            mark(svg, -1.0, 0.35, 10.0, &|s, (x, y)| {
                s.fill(&star_d(x, y, 10.0), ink)
            });
            mark(svg, 1.0, 0.58, 7.0, &|s, (x, y)| {
                s.fill(&star_d(x, y, 7.0), ink)
            });
        }
        Pattern::Bolts => {
            let (x, y0) = flank(a, 1.0, -0.15);
            let y1 = flank(a, 1.0, 0.8).1;
            let step = (y1 - y0) / 4.0;
            let mut d = format!("M{} {}", n(x), n(y0));
            for i in 1..=4 {
                let dx = if i % 2 == 1 { -6.0 } else { 0.0 };
                d.push_str(&format!("L{} {}", n(x + dx), n(y0 + step * i as f32)));
            }
            if clear_of_face(a, (x - 6.0, y0), 3.0) {
                svg.line_c(&d, 4.5, ink);
            }
        }
        Pattern::Scales => {
            for k in [0.1, 0.42, 0.74] {
                mark(svg, -1.0, k, 9.0, &|s, (x, y)| {
                    s.fill(
                        &format!("M{} {}a9 9 0 0 1 18 0v4h-18Z", n(x - 9.0), n(y)),
                        ink,
                    )
                });
            }
        }
        Pattern::Swirls => {
            for side in [-1.0, 1.0] {
                mark(svg, side, 0.42, 9.0, &|s, (x, y)| {
                    s.line_c(&swirl_d(x, y, 9.0), 3.0, ink)
                });
            }
        }
        Pattern::Gingham => belly_check(svg, a, ink, key),
    }
}

/// Three short stripes down from the top of the head, stopping above the face.
fn head_stripes(svg: &mut Svg, a: &Anchors, ink: &str) {
    let (cx, top) = a.head_top();
    let face_top = a.face.1 - 40.0 * a.face_scale;
    let len = (a.head_r.1 * 0.4).min(face_top - top);
    if len < 6.0 {
        return;
    }
    for dx in [-14.0f32, 0.0, 14.0] {
        let x = cx + dx * a.head_r.0 / 58.0;
        let l = if dx == 0.0 { len } else { len * 0.75 };
        let d = format!("M{} {}V{}", n(x), n(top - 4.0), n(top + l));
        svg.line_c(&d, 6.0, ink);
    }
}

/// A soft check on the belly only.
fn belly_check(svg: &mut Svg, a: &Anchors, ink: &str, key: usize) {
    let ((bx, by), (rx, ry)) = belly_region(a);
    let id = format!("check{key}");
    svg.raw(&format!(
        r#"<clipPath id="{id}"><path d="{}"/></clipPath><g clip-path="url(#{id})">"#,
        ellipse_d(bx, by, rx, ry)
    ));
    let soft = format!("{ink}55");
    let cell = 10.0;
    let mut x = bx - rx;
    while x < bx + rx {
        let d = format!(
            "M{} {}h{}V{}h-{}Z",
            n(x),
            n(by - ry),
            n(cell / 2.0),
            n(by + ry),
            n(cell / 2.0)
        );
        svg.fill(&d, &soft);
        x += cell;
    }
    let mut y = by - ry;
    while y < by + ry {
        let d = format!(
            "M{} {}H{}v{}H{}Z",
            n(bx - rx),
            n(y),
            n(bx + rx),
            n(cell / 2.0),
            n(bx - rx)
        );
        svg.fill(&d, &soft);
        y += cell;
    }
    svg.raw("</g>");
}
