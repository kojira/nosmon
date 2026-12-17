//! The bath picture: a tiled wall, a tub and steam behind the creature,
//! water, the tub front and foam in front of it. The creature is placed by
//! [`placement`] so its body sits in the water whatever its size.

use crate::render::BodyFit;
use crate::svg::{n, Svg};

/// Water surface y on the canvas.
const WATER: f32 = 176.0;
/// Tub inner half-width; the creature is shrunk to fit inside.
const TUB_HALF: f32 = 108.0;
/// Largest scale for the creature (the same as eating and play pictures).
const MAX_SCALE: f32 = 0.8;
const TILE: &str = "#e3f3f8";
const GROUT: &str = "#c6e3ee";
const FLOOR: &str = "#d4e6ec";
const TUB: &str = "#fbf7f0";
const TUB_SHADE: &str = "#e8e0d4";
const WATER_FILL: &str = "#a8dcf2";
const FOAM: &str = "#ffffff";
const FOAM_SHADE: &str = "#d6eefa";
const STEAM: &str = "#ffffffb0";

/// (x, y, scale) putting `fit.water_y` on the water line, centred in the tub.
pub fn placement(fit: BodyFit) -> (f32, f32, f32) {
    let s = MAX_SCALE.min((TUB_HALF - 20.0) / fit.half_w.max(1.0));
    (128.0 - fit.cx * s, WATER - fit.water_y * s, s)
}

/// Wall, floor, the far rim of the tub with water, and steam.
pub fn back(svg: &mut Svg) {
    svg.raw(&format!(
        r#"<rect x="0" y="0" width="256" height="256" fill="{TILE}"/>"#
    ));
    for k in 1..8 {
        let v = n(k as f32 * 32.0);
        svg.line_c(&format!("M{v} 0V200M0 {v}H256"), 2.0, GROUT);
    }
    svg.raw(&format!(
        r#"<rect x="0" y="200" width="256" height="56" fill="{FLOOR}"/>"#
    ));
    svg.line_c("M0 200H256", 3.0, GROUT);
    // Far rim and the water inside the tub.
    svg.ellipse(128.0, WATER, TUB_HALF + 8.0, 18.0, TUB, true);
    svg.ellipse(128.0, WATER + 2.0, TUB_HALF, 12.0, WATER_FILL, false);
    for (x, h) in [(44.0, 54.0), (212.0, 62.0), (128.0, 40.0)] {
        steam(svg, x, 128.0 - h * 0.6, h);
    }
}

/// A wavy wisp of steam rising from (x, y) by `h`.
fn steam(svg: &mut Svg, x: f32, y: f32, h: f32) {
    let q = h / 4.0;
    let d = format!(
        "M{} {}Q{} {} {} {}T{} {}T{} {}T{} {}",
        n(x),
        n(y),
        n(x - 8.0),
        n(y - q * 0.5),
        n(x),
        n(y - q),
        n(x),
        n(y - 2.0 * q),
        n(x),
        n(y - 3.0 * q),
        n(x),
        n(y - h)
    );
    svg.line_c(&d, 5.0, STEAM);
}

/// Water over the submerged body, the tub front, foam, bubbles and drips.
pub fn front(svg: &mut Svg) {
    let (l, r) = (128.0 - TUB_HALF - 8.0, 128.0 + TUB_HALF + 8.0);
    svg.ellipse(128.0, 244.0, TUB_HALF + 4.0, 8.0, "#00000022", false);
    // Clawed feet.
    for x in [52.0, 204.0] {
        svg.ellipse(x, 238.0, 12.0, 8.0, TUB_SHADE, true);
    }
    // Lower halves of the rim and the water, then the tub's front wall
    // below the rim: everything under the water line is hidden.
    let arc = |inset: f32, depth: f32| {
        format!(
            "M{a} {w}C{a} {d} {b} {d} {b} {w}",
            a = n(l + inset),
            b = n(r - inset),
            w = n(WATER),
            d = n(WATER + depth)
        )
    };
    svg.fill(&format!("{}Z", arc(0.0, 24.0)), TUB);
    svg.fill(&format!("{}Z", arc(8.0, 16.0)), WATER_FILL);
    svg.line_c(
        &format!("M{} {w}H{}", n(l + 12.0), n(r - 12.0), w = n(WATER)),
        3.0,
        "#d4f0fc",
    );
    let wall = format!(
        "{}L{r} 214Q{r} 236 {rr} 236H{ll}Q{l} 236 {l} 214Z",
        arc(0.0, 24.0),
        l = n(l),
        r = n(r),
        rr = n(r - 24.0),
        ll = n(l + 24.0)
    );
    svg.path(&wall, TUB);
    svg.line_c(
        &format!("M{} 214Q128 226 {} 214", n(l + 14.0), n(r - 14.0)),
        4.0,
        TUB_SHADE,
    );
    foam(svg);
    bubbles(svg);
    for (x, y) in [(30.0, 204.0), (232.0, 196.0), (40.0, 222.0)] {
        drop(svg, x, y);
    }
}

/// Foam piled along the water line: big at both ends, low in the middle so
/// it never covers the face.
fn foam(svg: &mut Svg) {
    let piles = [
        (30.0, 172.0, 18.0),
        (52.0, 164.0, 20.0),
        (74.0, 176.0, 14.0),
        (14.0, 184.0, 12.0),
        (226.0, 172.0, 18.0),
        (204.0, 162.0, 20.0),
        (184.0, 176.0, 14.0),
        (242.0, 186.0, 12.0),
    ];
    for &(x, y, r) in &piles {
        svg.circle(x, y, r, FOAM, true);
    }
    // Inner fill again so the circles read as one soft heap.
    for &(x, y, r) in &piles {
        svg.circle(x, y, r - 2.5, FOAM, false);
    }
    for &(x, y, r) in &piles {
        svg.ellipse(
            x + r * 0.25,
            y + r * 0.35,
            r * 0.5,
            r * 0.3,
            FOAM_SHADE,
            false,
        );
    }
    // A thin band of foam on the water in the middle, under the chin.
    for k in 0..7 {
        let x = 92.0 + k as f32 * 12.0;
        let y = WATER + 9.0 + if k % 2 == 0 { 0.0 } else { 2.0 };
        svg.ellipse(x, y, 8.0, 4.5, FOAM, false);
    }
    svg.line_c("M92 192Q128 198 164 192", 2.5, FOAM_SHADE);
}

/// Clip that keeps the creature above the tub bottom (long legs do not
/// poke out under it). Open before the creature group, close after it.
pub fn open_clip(svg: &mut Svg) {
    svg.raw(&format!(
        r#"<clipPath id="bath-tub"><rect x="0" y="0" width="256" height="{}"/></clipPath><g clip-path="url(#bath-tub)">"#,
        n(WATER + 30.0)
    ));
}

/// Loose bubbles floating up at the sides.
fn bubbles(svg: &mut Svg) {
    for (x, y, r) in [
        (36.0, 128.0, 9.0),
        (58.0, 104.0, 6.0),
        (26.0, 88.0, 5.0),
        (220.0, 122.0, 10.0),
        (200.0, 96.0, 6.0),
        (234.0, 76.0, 5.0),
        (82.0, 140.0, 4.0),
        (176.0, 140.0, 4.0),
    ] {
        svg.raw(&format!(
            r##"<circle cx="{}" cy="{}" r="{}" fill="#ffffff66" stroke="#7cc4f2" stroke-width="2.5"/>"##,
            n(x),
            n(y),
            n(r)
        ));
        svg.circle(x - r * 0.35, y - r * 0.35, r * 0.25, FOAM, false);
    }
}

/// A water drop hanging at (x, y).
fn drop(svg: &mut Svg, x: f32, y: f32) {
    let d = format!(
        "M{} {}Q{} {} {} {}Q{} {} {} {}Z",
        n(x),
        n(y - 9.0),
        n(x + 7.0),
        n(y + 2.0),
        n(x),
        n(y + 6.0),
        n(x - 7.0),
        n(y + 2.0),
        n(x),
        n(y - 9.0)
    );
    svg.fill(&d, "#7cc4f2");
}
