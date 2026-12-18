//! Props for play pictures, in canvas coordinates around a creature placed
//! by `action::placement`. `back` is drawn before the creature, `front` after.

use crate::action::PlayKind;
use crate::palette::OUTLINE;
use crate::svg::Svg;

const MUD: &str = "#8a5a3a";
const MUD2: &str = "#a8744a";
const WATER: &str = "#7cc4f2";
const GRASS: &str = "#5fae4a";
const GRASS2: &str = "#7fca5e";

pub fn back(svg: &mut Svg, kind: PlayKind) {
    match kind {
        PlayKind::Chase => {
            // Speed lines behind the runner and a friend's tail ahead.
            for (y, w) in [(120.0, 50.0), (150.0, 64.0), (180.0, 44.0), (206.0, 56.0)] {
                svg.line_c(&format!("M{}  {y}H{}", 70.0 - w, 70.0), 6.0, "#c8d8ee");
            }
            svg.line_c("M26 236Q40 226 54 236", 4.0, "#b8b0a0");
        }
        PlayKind::Ball => {
            svg.line_c("M140 80Q180 30 204 150", 4.0, "#c8c0d8");
        }
        PlayKind::Mud => {
            svg.ellipse(128.0, 228.0, 110.0, 20.0, MUD, true);
            svg.ellipse(100.0, 224.0, 30.0, 6.0, MUD2, false);
        }
        PlayKind::Water => {
            svg.ellipse(128.0, 228.0, 112.0, 20.0, WATER, true);
            svg.ellipse(170.0, 224.0, 30.0, 5.0, "#bfe6ff", false);
        }
        PlayKind::Hide => {
            // A bush the creature peeks out of.
            for (x, r) in [(60.0, 46.0), (128.0, 58.0), (196.0, 46.0)] {
                svg.circle(x, 222.0 - r * 0.4, r, GRASS, true);
            }
        }
        PlayKind::Kite => {
            svg.line_c("M150 160Q196 120 200 64", 2.5, OUTLINE);
            svg.path("M200 20L232 56L200 92L172 56Z", "#ff7a5c");
            svg.line_c("M200 20V92M172 56H232", 2.5, "#ffd0a0");
            svg.line_c("M200 92Q190 108 204 120Q214 132 200 144", 3.0, OUTLINE);
            for (x, y) in [(196.0, 108.0), (206.0, 128.0)] {
                svg.path(&format!("M{x} {y}l-8 -4v8Z"), "#ffd23a");
            }
        }
    }
}

pub fn front(svg: &mut Svg, kind: PlayKind) {
    match kind {
        PlayKind::Chase => {
            for (x, y) in [(66.0, 236.0), (52.0, 230.0), (80.0, 240.0)] {
                svg.circle(x, y, 7.0, "#e4dccc", false);
            }
        }
        PlayKind::Ball => {
            svg.circle(204.0, 196.0, 34.0, "#ff6b6b", true);
            svg.path("M172 190Q204 176 236 190Q204 212 172 190Z", "#ffffff");
            svg.circle(204.0, 196.0, 34.0, "none", true);
        }
        PlayKind::Mud => {
            for (x, y, r) in [
                (40.0, 150.0, 7.0),
                (214.0, 140.0, 9.0),
                (30.0, 196.0, 10.0),
                (226.0, 190.0, 7.0),
                (140.0, 214.0, 8.0),
            ] {
                svg.circle(x, y, r, MUD, true);
            }
            svg.ellipse(100.0, 172.0, 12.0, 7.0, MUD2, false);
            svg.ellipse(152.0, 128.0, 8.0, 6.0, MUD2, false);
        }
        PlayKind::Water => {
            for (x, s) in [(34.0, -1.0), (222.0, 1.0)] {
                for k in 0..3 {
                    let dx = s * (8.0 + k as f32 * 10.0);
                    let top = 170.0 - k as f32 * 18.0;
                    svg.line_c(
                        &format!(
                            "M{x} 220Q{} {} {} {}",
                            x + dx * 0.5,
                            top,
                            x + dx,
                            top + 10.0
                        ),
                        5.0,
                        WATER,
                    );
                }
            }
            for (x, y) in [(70.0, 120.0), (190.0, 110.0), (128.0, 70.0)] {
                svg.fill(
                    &format!(
                        "M{x} {}Q{} {y} {x} {}Q{} {y} {x} {}Z",
                        y - 10.0,
                        x + 7.0,
                        y + 8.0,
                        x - 7.0,
                        y - 10.0
                    ),
                    WATER,
                );
            }
        }
        PlayKind::Hide => {
            for (x, r) in [(40.0, 34.0), (100.0, 40.0), (160.0, 40.0), (220.0, 34.0)] {
                svg.circle(x, 240.0 - r * 0.2, r, GRASS2, true);
            }
            for x in [70.0, 130.0, 190.0] {
                svg.line_c(&format!("M{x} 214l-6 -16M{x} 214l6 -18"), 4.0, "#3f8f3a");
            }
        }
        PlayKind::Kite => {}
    }
}
