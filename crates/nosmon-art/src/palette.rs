//! Colour helpers. Everything is plain sRGB maths so output is deterministic.

use crate::color_sets::{color_set_index, COLOR_SETS};
use crate::genome::{Genome, Lightness};
use crate::model::Stage;

/// Outline colour shared by every part: a soft mid brown. A creature's own
/// lines are re-tinted toward its body colour (see [`Palette::ink`]).
pub const OUTLINE: &str = "#8a6458";
/// Outline width in the 256x256 viewBox.
pub const STROKE: f32 = 2.6;
/// Detail line widths at call sites (brows, mouths, lashes, ornament
/// details) are written against a 5-unit outline; [`crate::svg::Svg::line`]
/// scales them by this factor so they stay in proportion to [`STROKE`].
pub const DETAIL_SCALE: f32 = STROKE / 5.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Rgb {
    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Rgb { r, g, b }
    }

    pub fn from_hex(hex: u32) -> Self {
        let c = |s: u32| ((hex >> s) & 0xff) as f32 / 255.0;
        Rgb::new(c(16), c(8), c(0))
    }

    /// `h` in degrees, `s` and `l` in 0..=1.
    pub fn from_hsl(h: f32, s: f32, l: f32) -> Self {
        let h = h.rem_euclid(360.0) / 60.0;
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = l - c / 2.0;
        Rgb::new(r + m, g + m, b + m)
    }

    /// Linear blend: `t = 0` keeps `self`, `t = 1` gives `other`.
    pub fn mix(self, other: Rgb, t: f32) -> Rgb {
        let f = |a: f32, b: f32| a + (b - a) * t;
        Rgb::new(f(self.r, other.r), f(self.g, other.g), f(self.b, other.b))
    }

    pub fn lighten(self, t: f32) -> Rgb {
        self.mix(Rgb::new(1.0, 1.0, 1.0), t)
    }

    pub fn darken(self, t: f32) -> Rgb {
        self.mix(Rgb::new(0.0, 0.0, 0.0), t)
    }

    /// Hue (degrees), saturation and lightness (0..=1).
    pub fn to_hsl(self) -> (f32, f32, f32) {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let l = (max + min) / 2.0;
        if max == min {
            return (0.0, 0.0, l);
        }
        let d = max - min;
        let s = d / (1.0 - (2.0 * l - 1.0).abs());
        let h = if max == self.r {
            ((self.g - self.b) / d).rem_euclid(6.0)
        } else if max == self.g {
            (self.b - self.r) / d + 2.0
        } else {
            (self.r - self.g) / d + 4.0
        };
        (h * 60.0, s, l)
    }

    /// A deeper, warmer shade: lightness down by about half of `t` with the
    /// saturation kept soft, and yellows and greens nudged a little toward
    /// orange so they never turn olive.
    pub fn deepen(self, t: f32) -> Rgb {
        let (h, s, l) = self.to_hsl();
        let warm = if (40.0..=150.0).contains(&h) {
            -6.0
        } else {
            0.0
        };
        Rgb::from_hsl(h + warm, s.min(0.8), (l - t * 0.55).max(0.15))
    }

    pub fn desaturate(self, t: f32) -> Rgb {
        let g = 0.3 * self.r + 0.59 * self.g + 0.11 * self.b;
        self.mix(Rgb::new(g, g, g), t)
    }

    pub fn hex(self) -> String {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02x}{:02x}{:02x}", q(self.r), q(self.g), q(self.b))
    }
}

/// Resolved colours for one render.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub body: Rgb,
    pub belly: Rgb,
    pub pattern: Rgb,
    pub accent: Rgb,
    pub cheek: Rgb,
    /// Line colour for this creature: the outline brown leaning toward a
    /// darkened body colour.
    pub ink: Rgb,
}

/// Colours from the genome's colour set. The hue picks the set, the
/// lightness picks a shade inside it. Elements never tint the body; they
/// show through their ornaments.
pub fn palette(g: &Genome, stage: Stage) -> Palette {
    let set = &COLOR_SETS[color_set_index(g.hue)];
    let base = Rgb::from_hex(set.body);
    let deep = Rgb::from_hex(set.pattern);
    let (mut body, mut pattern) = match g.lightness {
        Lightness::Pale => (base.lighten(0.35), deep.lighten(0.1)),
        Lightness::Mid => (base, deep),
        // A deep body carries a lighter pattern of the same hue.
        Lightness::Deep => (base.mix(deep, 0.55), base.lighten(0.2)),
    };
    let mut accent = Rgb::from_hex(set.accent);
    if stage == Stage::Elder && g.elder_trait == crate::genome::ElderTrait::Faded {
        body = body.desaturate(0.3).lighten(0.08);
        pattern = pattern.desaturate(0.3).lighten(0.08);
        accent = accent.desaturate(0.2);
    }
    Palette {
        body,
        belly: Rgb::from_hex(set.belly),
        pattern,
        accent,
        cheek: Rgb::from_hex(set.cheek),
        ink: Rgb::from_hex(0x8a6458).mix(body.deepen(0.45), 0.25),
    }
}
