//! Ornament drawings for Grass, Thunder, Water, Fire, Wind and Earth.
//! Each is drawn around a local origin (0, 0) on its anchor.

use crate::parts::anchors::Pt;
use crate::parts::shapes::{bolt_d, swirl_d};
use crate::svg::{n, Svg};

pub use crate::parts::types_art2::*;

const LEAF: &str = "#6cc35a";
const YELLOW: &str = "#f6cf2a";
const BLUE: &str = "#4a9be8";
const FIRE: &str = "#f2643a";
const FIRE2: &str = "#ffb43a";
const MINT: &str = "#bff0e2";
const ROCK: &str = "#9c8a76";

pub fn sprout(svg: &mut Svg) {
    svg.line("M0 6V-16", 4.0);
    svg.path("M0 -14Q-6 -30 -24 -28Q-20 -12 0 -14Z", LEAF);
    svg.path("M0 -14Q6 -30 24 -28Q20 -12 0 -14Z", LEAF);
}

pub fn flower(svg: &mut Svg) {
    for k in 0..5 {
        let a = (k as f32 * 72.0).to_radians();
        svg.circle(8.0 * a.sin(), -8.0 * a.cos(), 6.0, "#ff9ec4", true);
    }
    svg.circle(0.0, 0.0, 5.0, YELLOW, true);
}

pub fn vine(svg: &mut Svg) {
    svg.line_c("M-6 6Q-18 -6 -10 -18Q-2 -26 -12 -34", 4.0, "#3f8f3a");
    svg.path("M-12 -16Q-24 -18 -24 -26Q-14 -26 -12 -16Z", LEAF);
    svg.path("M-8 0Q4 -4 6 -12Q-4 -10 -8 0Z", LEAF);
}

pub fn zig_tail(svg: &mut Svg) {
    svg.path("M-4 6L18 -6L12 -12L32 -30L26 -14L34 -12L8 12Z", YELLOW);
}

pub fn bolt_horns(svg: &mut Svg) {
    for s in [-1.0f32, 1.0] {
        svg.path(&bolt_d(s * 16.0, -10.0, 26.0), YELLOW);
    }
}

pub fn static_sparks(svg: &mut Svg) {
    svg.line_c("M10 -10l6 -6M14 0h9M10 10l6 6", 3.5, YELLOW);
}

pub fn head_fin(svg: &mut Svg) {
    svg.path("M-16 6Q-10 -24 8 -30Q4 -12 16 6Z", BLUE);
    svg.line("M-6 2L2 -18M4 4L6 -14", 2.0);
}

pub fn droplet(svg: &mut Svg) {
    svg.path(
        "M14 -18Q24 -4 22 2Q20 10 14 10Q8 10 6 2Q4 -4 14 -18Z",
        "#9fd4ff",
    );
    svg.circle(11.0, 0.0, 2.0, "#ffffff", false);
}

pub fn bubbles(svg: &mut Svg) {
    for (x, y, r) in [
        (-14.0, -10.0, 7.0),
        (-24.0, -26.0, 5.0),
        (-12.0, -36.0, 3.5),
    ] {
        svg.circle(x, y, r, "#d8f0ffcc", true);
        svg.circle(x - r * 0.35, y - r * 0.35, r * 0.25, "#ffffff", false);
    }
}

/// Fire mane: flame tongues around the head ellipse.
pub fn mane(svg: &mut Svg, r: Pt) {
    let mut d = String::new();
    for k in 0..=10 {
        let a = (-120.0 + k as f32 * 24.0).to_radians();
        let rr = if k % 2 == 0 { 1.28 } else { 1.02 };
        let (x, y) = (r.0 * rr * a.sin(), -r.1 * rr * a.cos());
        d.push(if k == 0 { 'M' } else { 'L' });
        d.push_str(&format!("{} {}", n(x), n(y)));
    }
    d.push_str(&format!("L{} {}Z", n(r.0 * 0.6), n(r.1 * 0.4)));
    svg.path(&d, FIRE);
}

pub fn fire_tail(svg: &mut Svg) {
    svg.path(
        "M-6 8Q16 4 22 -14Q20 -28 30 -40Q42 -20 30 0Q20 14 -6 14Z",
        FIRE,
    );
    svg.fill("M12 2Q24 -8 28 -24Q34 -10 26 2Z", FIRE2);
}

pub fn flame(svg: &mut Svg) {
    svg.path(
        "M0 4Q-14 -6 -6 -20Q-2 -28 0 -38Q14 -24 10 -10Q14 -4 0 4Z",
        FIRE,
    );
    svg.fill("M0 0Q-6 -8 0 -20Q6 -10 0 0Z", FIRE2);
}

/// Swirl wings sit on both sides of the body.
pub fn swirl_wings(svg: &mut Svg, half_w: f32) {
    for s in [-1.0f32, 1.0] {
        let x = s * (half_w + 10.0);
        svg.path(
            &format!(
                "M{} 6Q{} -30 {} -26Q{} -4 {} 10Z",
                n(s * half_w * 0.8),
                n(x),
                n(x + s * 18.0),
                n(x + s * 8.0),
                n(s * half_w * 0.8)
            ),
            MINT,
        );
        svg.line(&swirl_d(x + s * 4.0, -10.0, 8.0), 2.5);
    }
}

pub fn tuft(svg: &mut Svg) {
    svg.line_c("M-2 4Q-14 -10 2 -18Q14 -24 4 -32", 5.0, MINT);
    svg.line("M-2 4Q-14 -10 2 -18Q14 -24 4 -32", 1.5);
}

pub fn scarf(svg: &mut Svg) {
    svg.path("M-6 -40Q20 -34 46 -40L48 -30Q20 -24 -6 -30Z", "#e35d6a");
    svg.path("M-2 -32L-14 -6L-4 -4L4 -30Z", "#e35d6a");
}

pub fn rock_shell(svg: &mut Svg) {
    svg.path("M-30 -30L-4 -44L20 -34L22 -6L-6 6L-28 -6Z", ROCK);
    svg.line("M-4 -44L-8 -18L22 -6M-8 -18L-28 -6", 2.5);
}

pub fn sand(svg: &mut Svg) {
    for (x, y) in [
        (-44.0, 2.0),
        (-34.0, 6.0),
        (36.0, 4.0),
        (46.0, 0.0),
        (28.0, 8.0),
    ] {
        svg.circle(x, y, 3.0, "#e0c48c", false);
    }
}

pub fn moss(svg: &mut Svg) {
    svg.path("M-16 6Q-18 -6 -8 -8Q-4 -16 4 -10Q16 -12 16 6Z", "#7aa84e");
}
