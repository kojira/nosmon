//! The debut picture: a new stage's portrait on a festive background
//! (radial glow and sparkles in the creature's own colours). A larva gets
//! small sparkles, an adult light rays, an elder golden rings.

use base64::Engine as _;
use resvg::tiny_skia::Pixmap;

use crate::genome::Genome;
use crate::model::Stage;
use crate::palette::{palette, Rgb};
use crate::png::{render_png, PngError};
use crate::portrait_clean::clean_portrait;
use crate::svg::n;

/// Side of the debut picture in pixels (and of its viewBox).
pub const DEBUT_SIZE: u32 = 512;
const SIDE: f32 = DEBUT_SIZE as f32;
const MID: f32 = SIDE / 2.0;
/// The portrait fills this share of the side.
const PORTRAIT_SHARE: f32 = 0.82;
const GOLD: Rgb = Rgb::new(1.0, 0.82, 0.32);

/// Small deterministic random numbers for sparkle places.
struct Dice(u64);

impl Dice {
    /// 0..1
    fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
}

/// A four-pointed sparkle at (x, y) of radius `r`.
fn sparkle(x: f32, y: f32, r: f32, fill: &str, opacity: f32) -> String {
    let k = r * 0.22;
    format!(
        r#"<path d="M{x} {t}Q{xk} {yk} {rr} {y}Q{xk} {yk2} {x} {b}Q{xk2} {yk2} {l} {y}Q{xk2} {yk} {x} {t}Z" fill="{fill}" opacity="{o}"/>"#,
        x = n(x),
        y = n(y),
        t = n(y - r),
        b = n(y + r),
        l = n(x - r),
        rr = n(x + r),
        xk = n(x + k),
        xk2 = n(x - k),
        yk = n(y - k),
        yk2 = n(y + k),
        o = n(opacity),
    )
}

/// Sparkles scattered around the edge, away from the middle.
fn sparkles(dice: &mut Dice, count: usize, size: (f32, f32), colors: &[String]) -> String {
    let mut s = String::new();
    for i in 0..count {
        let angle = (i as f32 + dice.next() * 0.8) / count as f32 * std::f32::consts::TAU;
        let dist = MID * (0.62 + dice.next() * 0.3);
        let (x, y) = (MID + angle.cos() * dist, MID + angle.sin() * dist);
        let r = size.0 + dice.next() * (size.1 - size.0);
        let fill = &colors[i % colors.len()];
        s.push_str(&sparkle(x, y, r, fill, 0.75 + dice.next() * 0.25));
    }
    s
}

/// Long light rays from the middle (adults).
fn rays(color: &str, count: usize, turn: f32) -> String {
    let mut s = format!(r#"<g fill="{color}" opacity="0.32">"#);
    let reach = SIDE;
    let half = std::f32::consts::PI / count as f32 * 0.45;
    for i in 0..count {
        let a = turn + i as f32 / count as f32 * std::f32::consts::TAU;
        let p = |d: f32| (MID + d.cos() * reach, MID + d.sin() * reach);
        let (x1, y1) = p(a - half);
        let (x2, y2) = p(a + half);
        s.push_str(&format!(
            r#"<path d="M{m} {m}L{} {}L{} {}Z"/>"#,
            n(x1),
            n(y1),
            n(x2),
            n(y2),
            m = n(MID)
        ));
    }
    s.push_str("</g>");
    s
}

/// Golden rings around the middle (elders).
fn rings(gold: &str) -> String {
    let mut s = String::new();
    for (r, w, o) in [(150.0, 5.0, 0.55), (196.0, 3.5, 0.45), (236.0, 2.5, 0.35)] {
        s.push_str(&format!(
            r#"<circle cx="{m}" cy="{m}" r="{}" fill="none" stroke="{gold}" stroke-width="{}" opacity="{}"/>"#,
            n(r),
            n(w),
            n(o),
            m = n(MID)
        ));
    }
    s
}

/// The background SVG elements for `genome` at `stage` (no `<svg>` root).
fn background(genome: &Genome, stage: Stage) -> String {
    let pal = palette(genome, stage);
    let glow = pal.body.lighten(0.75).hex();
    let edge = pal.body.lighten(0.15).hex();
    let ray = pal.body.lighten(0.85).hex();
    let gold = GOLD.hex();
    let light = Rgb::new(1.0, 1.0, 1.0).hex();
    let accent = pal.accent.lighten(0.3).hex();
    let mut s = format!(
        r##"<defs><radialGradient id="glow" cx="50%" cy="50%" r="70%"><stop offset="0" stop-color="#fffdf6"/><stop offset="0.35" stop-color="{glow}"/><stop offset="1" stop-color="{edge}"/></radialGradient></defs><rect width="{v}" height="{v}" fill="url(#glow)"/>"##,
        v = n(SIDE)
    );
    let mut dice = Dice(genome.seed ^ 0x9e37_79b9_7f4a_7c15);
    match stage {
        Stage::Egg | Stage::Larva => {
            s.push_str(&sparkles(&mut dice, 14, (7.0, 14.0), &[light, accent]));
        }
        Stage::Adult => {
            s.push_str(&rays(&ray, 12, dice.next()));
            s.push_str(&sparkles(&mut dice, 10, (10.0, 22.0), &[light, accent]));
        }
        Stage::Elder => {
            s.push_str(&rays(&ray, 16, dice.next()));
            s.push_str(&rings(&gold));
            s.push_str(&sparkles(&mut dice, 12, (10.0, 24.0), &[gold, light]));
        }
    }
    s
}

/// True when the PNG's corners are see-through (a cleaned portrait).
fn has_clear_background(png: &[u8]) -> bool {
    let Ok(p) = Pixmap::decode_png(png) else {
        return false;
    };
    let (w, h) = (p.width(), p.height());
    [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)]
        .iter()
        .all(|&(x, y)| p.pixel(x, y).is_some_and(|c| c.alpha() < 16))
}

/// The debut SVG: background for `genome` at `stage` with `portrait` (a
/// PNG; a white background is cleaned away first) in the middle.
pub fn debut_svg(portrait: &[u8], genome: &Genome, stage: Stage) -> String {
    let cleaned;
    let png = if has_clear_background(portrait) {
        portrait
    } else {
        cleaned = clean_portrait(portrait).unwrap_or_else(|_| portrait.to_vec());
        &cleaned
    };
    let data = base64::engine::general_purpose::STANDARD.encode(png);
    let side = SIDE * PORTRAIT_SHARE;
    let at = (SIDE - side) / 2.0;
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 {v} {v}" width="{v}" height="{v}">{bg}<image x="{at}" y="{at}" width="{s}" height="{s}" preserveAspectRatio="xMidYMid meet" href="data:image/png;base64,{data}"/></svg>"#,
        v = n(SIDE),
        bg = background(genome, stage),
        at = n(at),
        s = n(side),
    )
}

/// [`debut_svg`] as a [`DEBUT_SIZE`] PNG.
pub fn render_debut_png(
    portrait: &[u8],
    genome: &Genome,
    stage: Stage,
) -> Result<Vec<u8>, PngError> {
    render_png(&debut_svg(portrait, genome, stage), DEBUT_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring_portrait(white: bool) -> Vec<u8> {
        let bg = if white {
            r##"<rect width="100" height="100" fill="#fff"/>"##
        } else {
            ""
        };
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">{bg}<circle cx="50" cy="50" r="30" fill="#e080a0"/></svg>"##
        );
        render_png(&svg, 200).unwrap()
    }

    #[test]
    fn a_debut_picture_differs_by_stage_and_shows_the_portrait() {
        let g = Genome::from_seed(7);
        let p = ring_portrait(false);
        let larva = debut_svg(&p, &g, Stage::Larva);
        let adult = debut_svg(&p, &g, Stage::Adult);
        let elder = debut_svg(&p, &g, Stage::Elder);
        assert!(larva.contains("<image"));
        assert!(!larva.contains("<circle") && adult.contains("<path d=\"M256 256"));
        assert!(elder.contains("<circle"), "elders get golden rings");
        let png = render_debut_png(&p, &g, Stage::Adult).unwrap();
        let px = Pixmap::decode_png(&png).unwrap();
        assert_eq!(px.width(), DEBUT_SIZE);
        assert_eq!(
            px.pixel(0, 0).unwrap().alpha(),
            255,
            "the background is filled"
        );
    }

    #[test]
    fn a_white_portrait_background_is_cleaned_away() {
        assert!(has_clear_background(&ring_portrait(false)));
        assert!(!has_clear_background(&ring_portrait(true)));
        let g = Genome::from_seed(1);
        let a = debut_svg(&ring_portrait(true), &g, Stage::Larva);
        let b = debut_svg(
            &clean_portrait(&ring_portrait(true)).unwrap(),
            &g,
            Stage::Larva,
        );
        assert_eq!(a, b);
    }
}
