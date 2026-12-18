//! Egg: shell shape, shell pattern and warmth cracks. No face.

use crate::genome::{ShellPattern, ShellShape};
use crate::geom::pb;
use crate::palette::{Palette, OUTLINE};
use crate::svg::{n, Svg};

/// Egg centre and radii for each shell shape.
pub fn shell_geom(shape: ShellShape) -> (f32, f32, f32, f32) {
    match shape {
        ShellShape::Oval => (128.0, 140.0, 64.0, 82.0),
        ShellShape::Round => (128.0, 146.0, 74.0, 76.0),
        ShellShape::Tall => (128.0, 136.0, 56.0, 88.0),
    }
}

/// Egg outline: a slightly pointed top.
pub fn shell_d(shape: ShellShape) -> String {
    let (cx, cy, rx, ry) = shell_geom(shape);
    let top = cy - ry;
    let bot = cy + ry;
    let mid = cy + ry * 0.15;
    pb().m(cx, top)
        .c(
            (cx + rx * 0.62, top),
            (cx + rx, mid - ry * 0.55),
            cx + rx,
            mid,
        )
        .c((cx + rx, bot - ry * 0.12), (cx + rx * 0.55, bot), cx, bot)
        .c(
            (cx - rx * 0.55, bot),
            (cx - rx, bot - ry * 0.12),
            cx - rx,
            mid,
        )
        .c((cx - rx, mid - ry * 0.55), (cx - rx * 0.62, top), cx, top)
        .z()
        .done()
}

pub fn draw(svg: &mut Svg, shape: ShellShape, pattern: ShellPattern, pal: &Palette, warmth: u8) {
    let (cx, cy, rx, ry) = shell_geom(shape);
    let d = shell_d(shape);
    let shell = pal.body.lighten(0.45).hex();
    let ink = pal.pattern.hex();
    svg.raw(&format!(
        r#"<clipPath id="shell"><path d="{d}"/></clipPath>"#
    ));
    svg.path(&d, &shell);
    svg.raw(r#"<g clip-path="url(#shell)">"#);
    shell_pattern(svg, pattern, cx, cy, rx, ry, &ink);
    // Soft shading on the right side.
    svg.fill(
        &crate::svg::ellipse_d(cx + rx * 0.7, cy + ry * 0.2, rx * 0.5, ry),
        "#00000014",
    );
    svg.raw("</g>");
    svg.line_c(&d, crate::palette::STROKE, OUTLINE);
    // Highlight.
    svg.fill(
        &crate::svg::ellipse_d(cx - rx * 0.42, cy - ry * 0.45, rx * 0.14, ry * 0.2),
        "#ffffffcc",
    );
    cracks(svg, cx, cy, rx, ry, warmth);
}

fn shell_pattern(svg: &mut Svg, p: ShellPattern, cx: f32, cy: f32, rx: f32, ry: f32, ink: &str) {
    let l = cx - rx;
    let w = rx * 2.0;
    match p {
        ShellPattern::Plain => {}
        ShellPattern::Dots => {
            for (i, (fx, fy)) in [
                (0.25, 0.3),
                (0.7, 0.22),
                (0.5, 0.55),
                (0.2, 0.72),
                (0.78, 0.68),
                (0.45, 0.88),
            ]
            .iter()
            .enumerate()
            {
                let r = if i % 2 == 0 { 11.0 } else { 8.0 };
                svg.circle(l + w * fx, cy - ry + 2.0 * ry * fy, r, ink, false);
            }
        }
        ShellPattern::Zigzag => {
            let y = cy + 4.0;
            let mut d = format!("M{} {}", n(l - 4.0), n(y));
            for i in 0..12 {
                let x = l + (i as f32 + 0.5) * w / 11.0;
                let yy = if i % 2 == 0 { y - 14.0 } else { y + 2.0 };
                d.push_str(&format!("L{} {}", n(x), n(yy)));
            }
            d.push_str(&format!(
                "L{} {}L{} {}Z",
                n(l + w + 4.0),
                n(y + 18.0),
                n(l - 4.0),
                n(y + 18.0)
            ));
            svg.fill(&d, ink);
        }
        ShellPattern::Stripes => {
            for k in [-0.4f32, 0.1, 0.6] {
                let y = cy + ry * k;
                svg.fill(
                    &format!(
                        "M{} {}H{}V{}H{}Z",
                        n(l - 5.0),
                        n(y),
                        n(l + w + 5.0),
                        n(y + 12.0),
                        n(l - 5.0)
                    ),
                    ink,
                );
            }
        }
        ShellPattern::Hearts | ShellPattern::Stars => {
            for (fx, fy, s) in [(0.3, 0.32, 1.0), (0.68, 0.5, 1.2), (0.36, 0.74, 0.9)] {
                let (x, y) = (l + w * fx, cy - ry + 2.0 * ry * fy);
                if p == ShellPattern::Hearts {
                    svg.fill(&crate::parts::shapes::heart_d(x, y, 9.0 * s), ink);
                } else {
                    svg.fill(&crate::parts::shapes::star_d(x, y, 11.0 * s), ink);
                }
            }
        }
        ShellPattern::Waves => {
            for k in [-0.25f32, 0.3] {
                let y = cy + ry * k;
                let mut d = format!("M{} {}", n(l - 6.0), n(y));
                let mut x = l - 6.0;
                while x < l + w {
                    d.push_str(&format!("q{} {} {} 0", n(8.0), n(-10.0), n(16.0)));
                    x += 16.0;
                }
                svg.line_c(&d, 7.0, ink);
            }
        }
        ShellPattern::Patches => {
            svg.fill(
                &crate::svg::ellipse_d(l + w * 0.3, cy - ry * 0.25, 20.0, 15.0),
                ink,
            );
            svg.fill(
                &crate::svg::ellipse_d(l + w * 0.75, cy + ry * 0.35, 16.0, 22.0),
                ink,
            );
        }
    }
}

/// One zigzag crack that runs in from the left edge and grows across the
/// shell with warmth (0..=100). Below 10 warmth there is no crack.
fn cracks(svg: &mut Svg, cx: f32, cy: f32, rx: f32, ry: f32, warmth: u8) {
    let w = warmth.min(100) as f32 / 100.0;
    if w < 0.1 {
        return;
    }
    let y = cy - ry * 0.12;
    let left = cx - rx * 0.98;
    let reach = rx * 1.96 * w;
    let steps = ((reach / 11.0).ceil() as usize).max(2);
    let mut d = format!("M{} {}", n(left), n(y));
    for k in 1..=steps {
        let x = left + reach * k as f32 / steps as f32;
        let yy = if k % 2 == 0 { y } else { y - 9.0 };
        d.push_str(&format!("L{} {}", n(x), n(yy)));
    }
    svg.line_c(&d, 3.0, OUTLINE);
}
