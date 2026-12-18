//! Ornament drawings for Flying, Robo, Ice, Light, Dark and Normal.

use crate::palette::{OUTLINE, STROKE};
use crate::parts::anchors::Pt;
use crate::parts::shapes::star_d;
use crate::svg::{n, Svg};

const WHITE: &str = "#ffffff";
const METAL: &str = "#b8c2cc";
const ICE: &str = "#c9f2fb";
const GOLD: &str = "#ffd84a";
const DARK: &str = "#4a3a66";

pub fn wings(svg: &mut Svg, half_w: f32) {
    for s in [-1.0f32, 1.0] {
        let x0 = s * half_w * 0.7;
        let x1 = s * (half_w + 34.0);
        let d = format!(
            "M{} 0Q{} -40 {} -34Q{} -20 {} -14Q{} -4 {} 4Z",
            n(x0),
            n(s * (half_w + 6.0)),
            n(x1),
            n(x1 - s * 4.0),
            n(x1 - s * 6.0),
            n(x1 - s * 10.0),
            n(x0)
        );
        svg.path(&d, WHITE);
    }
}

pub fn feather(svg: &mut Svg) {
    svg.path("M0 4Q-12 -14 -6 -34Q8 -18 0 4Z", "#a6c4f4");
    svg.line("M0 4L-5 -26", 2.0);
}

pub fn cloud(svg: &mut Svg) {
    svg.path(
        "M-14 0Q-22 0 -20 -8Q-18 -16 -8 -14Q-4 -24 8 -20Q18 -20 16 -10Q24 -8 20 0Z",
        WHITE,
    );
}

pub fn antenna(svg: &mut Svg) {
    svg.line("M0 6V-22", 4.0);
    svg.circle(0.0, -26.0, 6.0, "#ff5a5a", true);
}

pub fn bolt_nut(svg: &mut Svg) {
    svg.path("M-8 -12L0 -16L8 -12V-4L0 0L-8 -4Z", METAL);
    svg.circle(0.0, -8.0, 3.0, "#7d8a96", false);
}

pub fn monitor(svg: &mut Svg) {
    svg.path("M4 -16H24V0H4Z", "#263238");
    svg.line_c("M7 -8h4l2 -4l2 8l2 -4h4", 2.0, "#6cf2a0");
}

pub fn icicle_crown(svg: &mut Svg) {
    svg.path(
        "M-22 2L-16 -18L-10 0L-4 -26L2 0L8 -20L14 0L20 -14L24 4Z",
        ICE,
    );
}

pub fn snowflake(svg: &mut Svg) {
    let mut d = String::new();
    for k in 0..3 {
        let a = (k as f32 * 60.0).to_radians();
        let (dx, dy) = (10.0 * a.cos(), 10.0 * a.sin());
        d.push_str(&format!(
            "M{} {}L{} {}",
            n(14.0 - dx),
            n(-6.0 - dy),
            n(14.0 + dx),
            n(-6.0 + dy)
        ));
    }
    svg.line_c(&d, 2.5 + STROKE, OUTLINE);
    svg.line_c(&d, 2.5, ICE);
}

pub fn frost(svg: &mut Svg) {
    svg.line_c("M-20 -4l6 -6l4 4l6 -8l6 6", 3.0, ICE);
}

pub fn halo(svg: &mut Svg) {
    svg.line_c(
        "M-22 -22a22 6 0 1 0 44 0a22 6 0 1 0 -44 0",
        3.5 + STROKE,
        OUTLINE,
    );
    svg.line_c("M-22 -22a22 6 0 1 0 44 0a22 6 0 1 0 -44 0", 3.5, GOLD);
}

pub fn sparkles(svg: &mut Svg) {
    svg.fill(&star_d(16.0, -18.0, 7.0), GOLD);
    svg.fill(&star_d(24.0, -4.0, 4.5), GOLD);
}

/// Soft glow ring behind the head.
pub fn aura(svg: &mut Svg, r: Pt) {
    svg.ellipse(0.0, 0.0, r.0 + 18.0, r.1 + 18.0, "#fff3a866", false);
}

pub fn dark_horns(svg: &mut Svg) {
    for s in [-1.0f32, 1.0] {
        let d = format!(
            "M{} 4Q{} -14 {} -26Q{} -10 {} 6Z",
            n(s * 6.0),
            n(s * 10.0),
            n(s * 24.0),
            n(s * 20.0),
            n(s * 18.0)
        );
        svg.path(&d, DARK);
    }
}

pub fn shadow(svg: &mut Svg) {
    svg.ellipse(0.0, 4.0, 70.0, 12.0, "#4a3a6655", false);
}

pub fn moon(svg: &mut Svg) {
    svg.path("M18 -26A12 12 0 1 0 26 -4A9 9 0 1 1 18 -26Z", GOLD);
}

pub fn ribbon(svg: &mut Svg) {
    svg.path("M6 -14L-6 -22V-6Z", "#ff8fb0");
    svg.path("M6 -14L18 -22V-6Z", "#ff8fb0");
    svg.circle(6.0, -14.0, 3.5, "#ff8fb0", true);
}

pub fn ahoge(svg: &mut Svg) {
    svg.line("M0 4Q-4 -14 10 -20Q0 -24 -2 -32", 4.0);
}

pub fn bandage(svg: &mut Svg) {
    svg.path("M-12 -10L8 -20L12 -12L-8 -2Z", "#f6dcb8");
    svg.circle(0.0, -11.0, 1.2, "#c9a77a", false);
}
