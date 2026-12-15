//! Body patterns (10). Drawn over the whole canvas region of the body and
//! clipped to the body outline by the caller.

use crate::genome::Pattern;
use crate::palette::Palette;
use crate::parts::anchors::Anchors;
use crate::parts::shapes::{bolt_d, heart_d, star_d, swirl_d};
use crate::svg::{ellipse_d, n, Svg};

/// Grid of points covering the body box, skipping the face area so the face
/// stays readable.
fn spots(a: &Anchors, step: f32) -> Vec<(f32, f32)> {
    let (cx, cy) = a.head_c;
    let top = cy - a.head_r.1;
    let mut v = vec![];
    let mut row = 0;
    let mut y = top + step * 0.5;
    while y < a.ground {
        let off = if row % 2 == 0 { 0.0 } else { step * 0.5 };
        let mut x = cx - a.half_w - step + off;
        while x < cx + a.half_w + step {
            let fx = (x - a.face.0) / (46.0 * a.face_scale);
            let fy = (y - a.face.1) / (34.0 * a.face_scale);
            if fx * fx + fy * fy > 1.0 {
                v.push((x, y));
            }
            x += step;
        }
        y += step;
        row += 1;
    }
    v
}

pub fn draw(svg: &mut Svg, p: Pattern, a: &Anchors, pal: &Palette) {
    let ink = pal.pattern.hex();
    let ink = ink.as_str();
    let (cx, _) = a.head_c;
    let top = a.head_c.1 - a.head_r.1 - 10.0;
    let left = cx - a.half_w - 10.0;
    let right = cx + a.half_w + 10.0;
    match p {
        Pattern::None => {}
        Pattern::Patches => {
            svg.fill(&ellipse_d(left + 18.0, top + 40.0, 26.0, 22.0), ink);
            svg.fill(&ellipse_d(right - 14.0, a.ground - 30.0, 24.0, 28.0), ink);
        }
        Pattern::Stripes => {
            for k in 0..3 {
                let x = left + 6.0 + k as f32 * 9.0;
                let d = format!("M{} {}h-6l10 {}h6Z", n(x), n(top), n(a.ground - top));
                svg.fill(&d, ink);
                let x = right - 6.0 - k as f32 * 9.0;
                let d = format!("M{} {}h6l-10 {}h-6Z", n(x), n(top), n(a.ground - top));
                svg.fill(&d, ink);
            }
        }
        Pattern::Dots => spots(a, 26.0)
            .iter()
            .for_each(|&(x, y)| svg.circle(x, y, 5.0, ink, false)),
        Pattern::Hearts => spots(a, 30.0)
            .iter()
            .for_each(|&(x, y)| svg.fill(&heart_d(x, y, 6.0), ink)),
        Pattern::Stars => spots(a, 30.0)
            .iter()
            .for_each(|&(x, y)| svg.fill(&star_d(x, y, 7.0), ink)),
        Pattern::Bolts => spots(a, 34.0)
            .iter()
            .for_each(|&(x, y)| svg.fill(&bolt_d(x, y, 16.0), ink)),
        Pattern::Scales => {
            for &(x, y) in &spots(a, 16.0) {
                svg.line_c(
                    &format!("M{} {}a7 7 0 0 0 14 0", n(x - 7.0), n(y)),
                    2.5,
                    ink,
                );
            }
        }
        Pattern::Swirls => spots(a, 32.0)
            .iter()
            .for_each(|&(x, y)| svg.line_c(&swirl_d(x, y, 7.0), 2.5, ink)),
        Pattern::Gingham => {
            let soft = format!("{ink}66");
            let mut x = left;
            while x < right {
                svg.fill(
                    &format!("M{} {}h9V{}h-9Z", n(x), n(top), n(a.ground + 4.0)),
                    &soft,
                );
                x += 18.0;
            }
            let mut y = top;
            while y < a.ground {
                svg.fill(
                    &format!("M{} {}H{}v9H{}Z", n(left), n(y), n(right), n(left)),
                    &soft,
                );
                y += 18.0;
            }
        }
    }
}
