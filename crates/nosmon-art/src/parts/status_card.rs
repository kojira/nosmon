//! The status card: a card frame with a plain name plate on top (no text,
//! the name is in the reply), the creature on the left and one bar per
//! status on the right, each with an icon.

use crate::action::StatusBars;
use crate::palette::OUTLINE;
use crate::parts::care_props::{sparkle, stand};
use crate::parts::shapes::{heart_d, star_d};
use crate::render::BodyFit;
use crate::svg::{n, Svg};

/// Bars: left edge, length, first row y, row step.
const BAR_X: f32 = 168.0;
const BAR_LEN: f32 = 68.0;
const ROW0: f32 = 82.0;
const ROW: f32 = 30.0;
const BAR_FILL: [&str; 5] = ["#f2a23a", "#ff7a9c", "#7cc4f2", "#9fd36a", "#b48ae8"];

pub fn placement(fit: BodyFit) -> (f32, f32, f32) {
    stand(fit, 74.0, 222.0, 44.0)
}

pub fn back(svg: &mut Svg, _bars: StatusBars) {
    svg.raw(r##"<rect x="0" y="0" width="256" height="256" fill="#fff4dc"/>"##);
    svg.raw(&format!(
        r##"<rect x="8" y="8" width="240" height="240" rx="18" fill="#fffaf0" stroke="{OUTLINE}" stroke-width="3.5"/>"##
    ));
    svg.raw(r##"<rect x="18" y="58" width="126" height="180" rx="12" fill="#eef6ea"/>"##);
    // Name plate with ribbon tails.
    svg.path("M44 30L28 44L44 50Z", "#e46d6d");
    svg.path("M212 30L228 44L212 50Z", "#e46d6d");
    svg.raw(&format!(
        r##"<rect x="40" y="18" width="176" height="30" rx="10" fill="#ffd9a0" stroke="{OUTLINE}" stroke-width="3"/>"##
    ));
    svg.line_c("M56 33H200", 3.0, "#f2c27a");
    svg.path(&star_d(54.0, 33.0, 7.0), "#ffffff");
    svg.path(&star_d(202.0, 33.0, 7.0), "#ffffff");
}

pub fn front(svg: &mut Svg, bars: StatusBars) {
    match bars {
        StatusBars::Hatched(v) => {
            for (i, &value) in v.iter().enumerate() {
                let y = ROW0 + i as f32 * ROW;
                icon(svg, i, BAR_X - 14.0, y);
                bar(svg, y, value, BAR_FILL[i]);
            }
        }
        StatusBars::Egg(w) => {
            let y = ROW0 + 2.0 * ROW;
            svg.path(&heart_d(BAR_X - 14.0, y, 9.0), "#ff7a9c");
            bar(svg, y, w, "#ff9a5c");
            for (x, yy) in [(BAR_X + 20.0, y - 34.0), (BAR_X + 60.0, y + 34.0)] {
                sparkle(svg, x, yy, 8.0);
            }
        }
    }
}

/// A rounded bar filled to `value` (0..=100).
fn bar(svg: &mut Svg, y: f32, value: u8, fill: &str) {
    let h = 14.0;
    svg.raw(&format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="7" fill="#ece4d6"/>"##,
        n(BAR_X),
        n(y - h / 2.0),
        n(BAR_LEN),
        n(h)
    ));
    let w = BAR_LEN * value.min(100) as f32 / 100.0;
    if w > 0.0 {
        svg.raw(&format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="7" fill="{fill}"/>"##,
            n(BAR_X),
            n(y - h / 2.0),
            n(w.max(h)),
            n(h)
        ));
    }
    svg.raw(&format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="7" fill="none" stroke="{OUTLINE}" stroke-width="3"/>"##,
        n(BAR_X),
        n(y - h / 2.0),
        n(BAR_LEN),
        n(h)
    ));
}

/// Icons: bowl (hunger), heart (mood), bubbles (clean), potty (toilet),
/// star (bond).
fn icon(svg: &mut Svg, i: usize, x: f32, y: f32) {
    match i {
        0 => {
            svg.path(
                &format!(
                    "M{} {}H{}Q{} {} {} {}Q{} {} {} {}Z",
                    n(x - 10.0),
                    n(y - 3.0),
                    n(x + 10.0),
                    n(x + 9.0),
                    n(y + 9.0),
                    n(x),
                    n(y + 9.0),
                    n(x - 9.0),
                    n(y + 9.0),
                    n(x - 10.0),
                    n(y - 3.0)
                ),
                "#f4f1ea",
            );
            svg.ellipse(x, y - 5.0, 8.0, 4.0, "#ffffff", false);
        }
        1 => svg.path(&heart_d(x, y, 8.0), "#ff7a9c"),
        2 => {
            for (dx, dy, r) in [(-4.0, 3.0, 6.0), (5.0, -3.0, 5.0), (5.0, 7.0, 3.0)] {
                svg.circle(x + dx, y + dy, r, "#e6f6ff", true);
            }
        }
        3 => {
            svg.path(
                &format!(
                    "M{} {}Q{} {} {} {}Z",
                    n(x - 4.0),
                    n(y - 2.0),
                    n(x - 2.0),
                    n(y - 12.0),
                    n(x + 6.0),
                    n(y - 2.0)
                ),
                "#9fd3f0",
            );
            let bowl = format!(
                "M{l} {t}H{r}Q{r2} {b} {x} {b}Q{l2} {b} {l} {t}Z",
                l = n(x - 9.0),
                r = n(x + 9.0),
                r2 = n(x + 8.0),
                l2 = n(x - 8.0),
                t = n(y - 1.0),
                b = n(y + 10.0),
                x = n(x)
            );
            svg.path(&bowl, "#ffffff");
        }
        _ => svg.path(&star_d(x, y, 9.0), "#ffd23a"),
    }
}
