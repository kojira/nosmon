//! Ostrich lineage limbs and feathers: long two-toed legs, small wings, a
//! plume tail and the elder's white neck ruff.

use crate::genome::{LegThickness, Plumage};
use crate::palette::{Palette, Rgb, OUTLINE, STROKE};
use crate::parts::anchors::Anchors;
use crate::parts::ostrich::scallop_d;
use crate::svg::{n, Svg};
use std::fmt::Write;

/// Bare leg skin, mixed with the body colour so legs match the creature.
const SKIN: u32 = 0xf0b89a;
/// White used for elder neck feathers and the ruff.
pub const ELDER_WHITE: &str = "#f8f6f2";

fn skin(pal: &Palette) -> String {
    Rgb::from_hex(SKIN).mix(pal.body, 0.3).hex()
}

/// Half-width of a leg (thigh, shin).
fn leg_hw(t: LegThickness) -> (f32, f32) {
    match t {
        LegThickness::Thin => (9.0, 3.5),
        LegThickness::Mid => (11.0, 5.0),
        LegThickness::Thick => (13.0, 6.5),
    }
}

/// Two long legs from the hips to the ground with two-toed feet.
pub fn legs(svg: &mut Svg, t: LegThickness, a: &Anchors, pal: &Palette) {
    let (thigh, shin) = leg_hw(t);
    let skin = skin(pal);
    let dark = pal.body.darken(0.15).hex();
    for (i, &(hx, hy)) in a.hips.iter().enumerate() {
        let s = if i == 0 { -1.0 } else { 1.0 };
        let fx = hx + s * 4.0;
        let g = a.ground;
        let knee = (hx + s * 2.0, hy + (g - hy) * 0.45);
        let shin_d = format!(
            "M{} {}L{} {}L{} {}L{} {}Z",
            n(knee.0 - shin),
            n(knee.1),
            n(fx - shin),
            n(g - 4.0),
            n(fx + shin),
            n(g - 4.0),
            n(knee.0 + shin),
            n(knee.1)
        );
        svg.path(&shin_d, &skin);
        // Two toes: a long front toe and a short outer one.
        let toes = format!(
            "M{x} {y}Q{a} {b} {c} {y2}M{x} {y}Q{d} {b} {e} {y2}",
            x = n(fx),
            y = n(g - 5.0),
            a = n(fx + s * 8.0),
            b = n(g - 2.0),
            c = n(fx + s * 16.0),
            y2 = n(g + 1.0),
            d = n(fx - s * 3.0),
            e = n(fx - s * 7.0)
        );
        svg.line_c(&toes, shin + 1.0 + STROKE, OUTLINE);
        svg.line_c(&toes, shin + 1.0, &skin);
        svg.ellipse(knee.0, knee.1, shin + 2.0, shin + 2.5, &skin, true);
        // Feathered thigh tucked under the torso.
        svg.ellipse(hx, hy, thigh, thigh * 1.3, &dark, true);
    }
}

/// Small folded wings at the shoulders, hanging down with feather tips at
/// the bottom; fuller plumage gives more tips.
pub fn wings(svg: &mut Svg, p: Plumage, a: &Anchors, pal: &Palette) {
    let fill = pal.body.darken(0.12).hex();
    let tips = match p {
        Plumage::Sparse => 2,
        Plumage::Fluffy => 3,
        Plumage::Lush => 4,
    };
    let mut d = String::from("M-8 -10Q14 -16 20 4Q22 16 18 26");
    // Zigzag feather tips from the outer edge back to the body.
    let w = 26.0 / tips as f32;
    for k in 0..tips {
        let x = 18.0 - (k as f32 + 1.0) * w;
        let _ = write!(d, "L{} {}L{} {}", n(x + w * 0.5), n(20.0), n(x), n(28.0));
    }
    d.push_str("Q-10 14 -8 -10Z");
    for (i, &(x, y)) in a.shoulders.iter().enumerate() {
        let m = if i == 0 { " scale(-1 1)" } else { "" };
        svg.open_group(&format!("translate({} {}){m}", n(x), n(y)));
        svg.path(&d, &fill);
        svg.close_group();
    }
}

/// Plume of feathers fanning up and back from the tail anchor.
pub fn plume(svg: &mut Svg, p: Plumage, a: &Anchors, pal: &Palette) {
    let count = match p {
        Plumage::Sparse => 3,
        Plumage::Fluffy => 4,
        Plumage::Lush => 5,
    };
    let fills = [pal.body.darken(0.2).hex(), pal.pattern.hex()];
    svg.open_group(&format!("translate({} {})", n(a.tail.0), n(a.tail.1)));
    for k in 0..count {
        let deg = -10.0 + k as f32 * 22.0;
        svg.open_group(&format!("rotate({})", n(deg)));
        svg.path("M0 4Q-11 -18 0 -44Q11 -18 0 4Z", &fills[k % 2]);
        svg.close_group();
    }
    svg.close_group();
}

/// Elder ruff: a white feather collar where the neck meets the torso.
pub fn ruff(svg: &mut Svg, a: &Anchors) {
    let (cx, ty) = a.torso_c;
    let top = ty - (a.torso_bottom - ty);
    let d = scallop_d(cx, top + 2.0, 24.0, 10.0, 12, 0.12);
    svg.path(&d, ELDER_WHITE);
}
