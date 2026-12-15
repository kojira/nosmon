//! Small reusable glyph paths (hearts, stars, bolts, swirls).

use crate::svg::n;

/// Heart centred at (x, y) with half-width `s`.
pub fn heart_d(x: f32, y: f32, s: f32) -> String {
    format!(
        "M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}Z",
        n(x),
        n(y + s * 0.9),
        n(x - s * 1.4),
        n(y - s * 0.1),
        n(x - s * 0.6),
        n(y - s * 1.2),
        n(x),
        n(y - s * 0.4),
        n(x + s * 0.6),
        n(y - s * 1.2),
        n(x + s * 1.4),
        n(y - s * 0.1),
        n(x),
        n(y + s * 0.9)
    )
}

/// Five-point star centred at (x, y) with outer radius `r`.
pub fn star_d(x: f32, y: f32, r: f32) -> String {
    let mut d = String::new();
    for i in 0..10 {
        let a = (i as f32 * 36.0 - 90.0).to_radians();
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        d.push(if i == 0 { 'M' } else { 'L' });
        d.push_str(&format!("{} {}", n(x + rr * a.cos()), n(y + rr * a.sin())));
    }
    d.push('Z');
    d
}

/// Lightning bolt centred at (x, y), height `h`.
pub fn bolt_d(x: f32, y: f32, h: f32) -> String {
    let s = h / 10.0;
    format!(
        "M{} {}L{} {}L{} {}L{} {}L{} {}L{} {}Z",
        n(x + 1.5 * s),
        n(y - 5.0 * s),
        n(x - 2.5 * s),
        n(y + 0.5 * s),
        n(x + 0.2 * s),
        n(y + 0.5 * s),
        n(x - 1.5 * s),
        n(y + 5.0 * s),
        n(x + 2.8 * s),
        n(y - 1.0 * s),
        n(x),
        n(y - 1.0 * s)
    )
}

/// Open spiral stroke centred at (x, y) with outer radius `r`.
pub fn swirl_d(x: f32, y: f32, r: f32) -> String {
    let mut d = format!("M{} {}", n(x), n(y));
    for i in 1..=18 {
        let t = i as f32 / 18.0;
        let a = t * 4.0 * std::f32::consts::PI;
        d.push_str(&format!(
            "L{} {}",
            n(x + r * t * a.cos()),
            n(y + r * t * a.sin())
        ));
    }
    d
}

/// Diamond (rhombus) centred at (x, y).
pub fn diamond_d(x: f32, y: f32, rx: f32, ry: f32) -> String {
    format!(
        "M{} {}L{} {}L{} {}L{} {}Z",
        n(x),
        n(y - ry),
        n(x + rx),
        n(y),
        n(x),
        n(y + ry),
        n(x - rx),
        n(y)
    )
}
