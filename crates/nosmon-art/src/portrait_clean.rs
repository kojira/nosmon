//! Turns a generated picture (one creature on a white background) into a
//! portrait: the white connected to the picture's edge becomes transparent
//! (its rim softened), the creature is cut out, centred on a square with a
//! margin and scaled to [`PORTRAIT_SIZE`].

use std::collections::VecDeque;

use resvg::tiny_skia::{FilterQuality, Pixmap, PixmapPaint, PremultipliedColorU8, Transform};

/// Side of a portrait in pixels.
pub const PORTRAIT_SIZE: u32 = 512;
/// A pixel is background white when every channel is at least this.
const WHITE: u8 = 232;
/// Margin around the creature, as a share of the square's side.
const MARGIN: f32 = 0.06;

#[derive(Debug, PartialEq, Eq)]
pub enum CleanError {
    NotPng,
    /// No white background around the creature (nothing became clear).
    NoBackground,
    /// Nothing but background.
    NoCreature,
    Encode,
}

impl std::fmt::Display for CleanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            CleanError::NotPng => "not a PNG",
            CleanError::NoBackground => "no white background",
            CleanError::NoCreature => "no creature on the picture",
            CleanError::Encode => "cannot encode PNG",
        };
        f.write_str(s)
    }
}

impl std::error::Error for CleanError {}

/// The generated picture `raw` as a transparent square portrait PNG.
pub fn clean_portrait(raw: &[u8]) -> Result<Vec<u8>, CleanError> {
    let mut p = Pixmap::decode_png(raw).map_err(|_| CleanError::NotPng)?;
    let clear = clear_background(&mut p);
    let total = (p.width() * p.height()) as usize;
    if clear == 0 {
        return Err(CleanError::NoBackground);
    }
    if clear == total {
        return Err(CleanError::NoCreature);
    }
    let (x0, y0, x1, y1) = bounds(&p).ok_or(CleanError::NoCreature)?;
    let (w, h) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
    let side = PORTRAIT_SIZE as f32;
    let s = side * (1.0 - 2.0 * MARGIN) / w.max(h);
    let mut out = Pixmap::new(PORTRAIT_SIZE, PORTRAIT_SIZE).ok_or(CleanError::Encode)?;
    let paint = PixmapPaint {
        quality: FilterQuality::Bicubic,
        ..PixmapPaint::default()
    };
    let tx = (side - w * s) / 2.0 - x0 as f32 * s;
    let ty = (side - h * s) / 2.0 - y0 as f32 * s;
    out.draw_pixmap(
        0,
        0,
        p.as_ref(),
        &paint,
        Transform::from_row(s, 0.0, 0.0, s, tx, ty),
        None,
    );
    out.encode_png().map_err(|_| CleanError::Encode)
}

fn is_white(c: PremultipliedColorU8) -> bool {
    c.alpha() == 255 && c.red() >= WHITE && c.green() >= WHITE && c.blue() >= WHITE
}

/// Clears the white region connected to the edge; softens the pixels next
/// to it by how light they are. Returns how many pixels were cleared.
fn clear_background(p: &mut Pixmap) -> usize {
    let (w, h) = (p.width() as usize, p.height() as usize);
    let px = p.pixels_mut();
    let mut clear = vec![false; w * h];
    let mut queue: VecDeque<usize> = VecDeque::new();
    let edge = (0..w).flat_map(|x| [x, (h - 1) * w + x]);
    let sides = (0..h).flat_map(|y| [y * w, y * w + w - 1]);
    for i in edge.chain(sides) {
        if !clear[i] && is_white(px[i]) {
            clear[i] = true;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        let (x, y) = (i % w, i / w);
        let near = [
            (x > 0).then(|| i - 1),
            (x + 1 < w).then(|| i + 1),
            (y > 0).then(|| i - w),
            (y + 1 < h).then(|| i + w),
        ];
        for j in near.into_iter().flatten() {
            if !clear[j] && is_white(px[j]) {
                clear[j] = true;
                queue.push_back(j);
            }
        }
    }
    let mut count = 0;
    for i in 0..w * h {
        if clear[i] {
            px[i] = PremultipliedColorU8::TRANSPARENT;
            count += 1;
        }
    }
    for i in 0..w * h {
        let (x, y) = (i % w, i / w);
        let rim = !clear[i]
            && ((x > 0 && clear[i - 1])
                || (x + 1 < w && clear[i + 1])
                || (y > 0 && clear[i - w])
                || (y + 1 < h && clear[i + w]));
        if rim {
            px[i] = soften(px[i]);
        }
    }
    count
}

/// Below this lightness a rim pixel stays solid.
const RIM_DARK: u32 = 150;

/// A rim pixel made partly clear: the closer to white, the clearer.
fn soften(c: PremultipliedColorU8) -> PremultipliedColorU8 {
    let light = c.red().min(c.green()).min(c.blue()) as u32;
    let a = ((255 - light.max(RIM_DARK)) * 255 / (255 - RIM_DARK)).max(40);
    let m = |v: u8| (v as u32 * a / 255) as u8;
    PremultipliedColorU8::from_rgba(m(c.red()), m(c.green()), m(c.blue()), a as u8).unwrap_or(c)
}

/// Bounding box of the pixels that are not clear.
fn bounds(p: &Pixmap) -> Option<(u32, u32, u32, u32)> {
    let w = p.width();
    let mut b: Option<(u32, u32, u32, u32)> = None;
    for (i, c) in p.pixels().iter().enumerate() {
        if c.alpha() > 0 {
            let (x, y) = (i as u32 % w, i as u32 / w);
            b = Some(match b {
                None => (x, y, x, y),
                Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
            });
        }
    }
    b
}
