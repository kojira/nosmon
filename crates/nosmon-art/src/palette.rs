//! Colour helpers. Everything is plain sRGB maths so output is deterministic.

use crate::genome::{Genome, Lightness};
use crate::model::{Element, Stage, Types};

/// Single outline colour shared by every part (thick, uniform line art).
pub const OUTLINE: &str = "#3b2f3a";
/// Outline width in the 256x256 viewBox.
pub const STROKE: f32 = 5.0;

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

    pub fn desaturate(self, t: f32) -> Rgb {
        let g = 0.3 * self.r + 0.59 * self.g + 0.11 * self.b;
        self.mix(Rgb::new(g, g, g), t)
    }

    pub fn hex(self) -> String {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02x}{:02x}{:02x}", q(self.r), q(self.g), q(self.b))
    }
}

/// How far the base colour is pulled toward the primary element colour.
pub const ELEMENT_TINT: f32 = 0.4;

pub fn element_color(e: Element) -> Rgb {
    Rgb::from_hex(match e {
        Element::Grass => 0x6cc35a,
        Element::Thunder => 0xf6cf2a,
        Element::Water => 0x4a9be8,
        Element::Fire => 0xf2643a,
        Element::Wind => 0x8fdcc8,
        Element::Earth => 0xb08355,
        Element::Flying => 0xa6c4f4,
        Element::Robo => 0x9aa6b2,
        Element::Ice => 0xb4ecf6,
        Element::Light => 0xfff0a0,
        Element::Dark => 0x6a5590,
        Element::Normal => 0xe8d8c0,
    })
}

/// Resolved colours for one render.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub body: Rgb,
    pub belly: Rgb,
    pub pattern: Rgb,
    pub accent: Rgb,
    pub cheek: Rgb,
}

pub fn palette(g: &Genome, stage: Stage, types: Types) -> Palette {
    let (s, l) = match g.lightness {
        Lightness::Pale => (0.55, 0.84),
        Lightness::Mid => (0.6, 0.72),
        Lightness::Deep => (0.5, 0.58),
    };
    let hue = g.hue as f32;
    let mut body = Rgb::from_hsl(hue, s, l);
    // Normal is the neutral element: it does not shift the base colour.
    if types.primary != Element::Normal {
        body = body.mix(element_color(types.primary), ELEMENT_TINT);
    }
    let pattern_hue = hue + 180.0 + g.pattern_hue_shift as f32;
    let mut pattern = Rgb::from_hsl(pattern_hue, 0.55, if l > 0.7 { 0.62 } else { 0.78 });
    if stage == Stage::Elder && g.elder_trait == crate::genome::ElderTrait::Faded {
        body = body.desaturate(0.45).lighten(0.1);
        pattern = pattern.desaturate(0.45);
    }
    Palette {
        body,
        belly: body.lighten(0.55),
        pattern,
        accent: element_color(types.primary),
        cheek: Rgb::from_hex(0xff8fa8),
    }
}
