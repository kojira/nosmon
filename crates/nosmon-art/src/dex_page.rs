//! The dex page: a decorated band on top and one cell per species, rows in
//! growth order (egg and larvae, adults, elders, venerable elders). A found
//! species shows a creature; a missing one a dark silhouette and "?". Every
//! cell has its number drawn as strokes (no fonts at render time).
//! Each creature is rasterised on its own and composited, so the clip ids
//! inside the creature SVGs never clash.

use resvg::tiny_skia::{Pixmap, PixmapPaint, PremultipliedColorU8, Transform};

use crate::palette::OUTLINE;
use crate::parts::shapes::star_d;
use crate::png::{render_pixmap, PngError};
use crate::svg::{n, Svg};

/// Page side in SVG units and in pixels.
pub const DEX_PAGE: u32 = 768;
const CELL_W: f32 = 140.0;
const CELL_H: f32 = 150.0;
const GAP: f32 = 8.0;
const ROW0: f32 = 118.0;
const ROW_STEP: f32 = 158.0;
/// The creature square inside a cell.
const ART: f32 = 124.0;
/// Paper around the cell on a species card.
const CARD_MARGIN: f32 = 6.0;

/// One species on the page. `creature` is a full creature SVG (from
/// [`crate::render_svg`]); for a missing species it is drawn as a silhouette.
#[derive(Debug, Clone, Copy)]
pub struct DexCell<'a> {
    pub no: u32,
    pub found: bool,
    pub creature: &'a str,
}

/// Top-left corner of every cell: `rows` gives how many cells each row has.
fn cell_origins(rows: &[usize]) -> Vec<(f32, f32)> {
    let mut v = Vec::new();
    for (r, &count) in rows.iter().enumerate() {
        let width = count as f32 * CELL_W + count.saturating_sub(1) as f32 * GAP;
        let x0 = (DEX_PAGE as f32 - width) / 2.0;
        for i in 0..count {
            v.push((x0 + i as f32 * (CELL_W + GAP), ROW0 + r as f32 * ROW_STEP));
        }
    }
    v
}

/// The whole page, `rows` cells per row in the order of `cells`.
pub fn render_dex_page_png(cells: &[DexCell], rows: &[usize]) -> Result<Vec<u8>, PngError> {
    let origins = cell_origins(rows);
    let mut back = page_svg();
    band(&mut back);
    for (c, &(x, y)) in cells.iter().zip(&origins) {
        cell_back(&mut back, x, y, c.found);
    }
    let mut front = page_svg();
    for (c, &(x, y)) in cells.iter().zip(&origins) {
        cell_front(&mut front, x, y, c);
    }
    let placed: Vec<(DexCell, (f32, f32))> = cells.iter().copied().zip(origins).collect();
    compose(back, front, &placed, 1.0)
}

/// One species alone, large: the same cell scaled up to the whole page.
pub fn render_dex_card_png(cell: DexCell) -> Result<Vec<u8>, PngError> {
    let side = CELL_H + 2.0 * CARD_MARGIN;
    let s = DEX_PAGE as f32 / side;
    let (x, y) = ((side - CELL_W) / 2.0, CARD_MARGIN);
    let mut back = page_svg();
    back.raw(r##"<rect x="0" y="0" width="768" height="768" fill="#fff4dc"/>"##);
    back.open_group(&format!("scale({})", n(s)));
    cell_back(&mut back, x, y, cell.found);
    back.close_group();
    let mut front = page_svg();
    front.open_group(&format!("scale({})", n(s)));
    cell_front(&mut front, x, y, &cell);
    front.close_group();
    compose(back, front, &[(cell, (x, y))], s)
}

fn page_svg() -> Svg {
    let mut svg = Svg::default();
    svg.raw(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {v} {v}" width="{v}" height="{v}">"#,
        v = DEX_PAGE
    ));
    svg
}

/// Back layer, creatures, front layer; cell coordinates are scaled by `s`.
fn compose(
    mut back: Svg,
    mut front: Svg,
    cells: &[(DexCell, (f32, f32))],
    s: f32,
) -> Result<Vec<u8>, PngError> {
    back.raw("</svg>");
    front.raw("</svg>");
    let mut page = render_pixmap(&back.buf, DEX_PAGE)?;
    let art = (ART * s).round() as u32;
    for (c, (x, y)) in cells {
        let mut p = render_pixmap(c.creature, art)?;
        if !c.found {
            silhouette(&mut p);
        }
        let (px, py) = ((x + (CELL_W - ART) / 2.0) * s, (y + 4.0) * s);
        page.draw_pixmap(
            px.round() as i32,
            py.round() as i32,
            p.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    let top = render_pixmap(&front.buf, DEX_PAGE)?;
    page.draw_pixmap(
        0,
        0,
        top.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
    page.encode_png()
        .map_err(|e| PngError::Encode(e.to_string()))
}

/// Paints every visible pixel a dark plum, keeping its alpha.
fn silhouette(p: &mut Pixmap) {
    const DARK: [u8; 3] = [52, 42, 58];
    for px in p.pixels_mut() {
        let a = px.alpha();
        // the ground shadow stays faint
        let a = if a < 80 { a / 2 } else { a };
        let c = DARK.map(|v| (v as u16 * a as u16 / 255) as u8);
        if let Some(dark) = PremultipliedColorU8::from_rgba(c[0], c[1], c[2], a) {
            *px = dark;
        }
    }
}

/// Paper, frame and the decorated band (a ribbon with stars, no text).
fn band(svg: &mut Svg) {
    svg.raw(r##"<rect x="0" y="0" width="768" height="768" fill="#fff4dc"/>"##);
    svg.raw(&format!(
        r##"<rect x="8" y="8" width="752" height="752" rx="26" fill="#fffaf0" stroke="{OUTLINE}" stroke-width="6"/>"##
    ));
    svg.path("M130 40L94 62L130 84Z", "#e46d6d");
    svg.path("M638 40L674 62L638 84Z", "#e46d6d");
    svg.raw(&format!(
        r##"<rect x="120" y="28" width="528" height="64" rx="18" fill="#ffd9a0" stroke="{OUTLINE}" stroke-width="5"/>"##
    ));
    svg.line_c("M160 60H608", 5.0, "#f2c27a");
    for (x, r) in [(150.0, 14.0), (618.0, 14.0), (384.0, 18.0)] {
        svg.path(&star_d(x, 60.0, r), "#ffffff");
    }
    for x in [267.0, 501.0] {
        svg.circle(x, 60.0, 7.0, "#ff9a9a", false);
    }
}

fn cell_back(svg: &mut Svg, x: f32, y: f32, found: bool) {
    let fill = if found { "#eef6ea" } else { "#e6e0ea" };
    svg.raw(&format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="14" fill="{fill}" stroke="{OUTLINE}" stroke-width="3"/>"##,
        n(x),
        n(y),
        n(CELL_W),
        n(CELL_H)
    ));
}

fn cell_front(svg: &mut Svg, x: f32, y: f32, c: &DexCell) {
    let (cx, py) = (x + CELL_W / 2.0, y + CELL_H - 15.0);
    let plate = if c.found { "#ffd9a0" } else { "#cfc6d6" };
    svg.raw(&format!(
        r##"<rect x="{}" y="{}" width="54" height="22" rx="8" fill="{plate}" stroke="{OUTLINE}" stroke-width="2.5"/>"##,
        n(cx - 27.0),
        n(py - 11.0)
    ));
    number(svg, cx, py, c.no);
    if !c.found {
        question(svg, cx, y + 62.0);
    }
}

/// A white "?" with a dark outline, over the silhouette.
fn question(svg: &mut Svg, x: f32, y: f32) {
    let d = format!(
        "M{} {}Q{} {} {} {}Q{} {} {} {}Q{} {} {} {}V{}",
        n(x - 12.0),
        n(y - 14.0),
        n(x - 12.0),
        n(y - 30.0),
        n(x),
        n(y - 30.0),
        n(x + 13.0),
        n(y - 30.0),
        n(x + 13.0),
        n(y - 18.0),
        n(x + 13.0),
        n(y - 9.0),
        n(x),
        n(y - 4.0),
        n(y + 4.0)
    );
    svg.line_c(&d, 13.0, OUTLINE);
    svg.line_c(&d, 7.0, "#ffffff");
    svg.circle(x, y + 17.0, 6.5, OUTLINE, false);
    svg.circle(x, y + 17.0, 3.5, "#ffffff", false);
}

/// Seven-segment strokes per digit: a b c d e f g (top, top right, bottom
/// right, bottom, bottom left, top left, middle).
const SEGMENTS: [u8; 10] = [
    0b1111110, 0b0110000, 0b1101101, 0b1111001, 0b0110011, 0b1011011, 0b1011111, 0b1110000,
    0b1111111, 0b1111011,
];

/// `no` centred at (x, y) as rounded strokes, 12 units tall.
fn number(svg: &mut Svg, x: f32, y: f32, no: u32) {
    let text = no.to_string();
    let (w, h, step) = (6.0, 6.0, 11.0);
    let left = x - (text.len() as f32 - 1.0) * step / 2.0;
    for (i, ch) in text.chars().enumerate() {
        let Some(d) = ch.to_digit(10) else { continue };
        let bits = SEGMENTS[d as usize];
        let (cx, t, m, b) = (left + i as f32 * step, y - h, y, y + h);
        let (l, r) = (cx - w / 2.0, cx + w / 2.0);
        let segs = [
            (l, t, r, t),
            (r, t, r, m),
            (r, m, r, b),
            (l, b, r, b),
            (l, m, l, b),
            (l, t, l, m),
            (l, m, r, m),
        ];
        for (k, (x1, y1, x2, y2)) in segs.iter().enumerate() {
            if bits & (1 << (6 - k)) != 0 {
                let d = format!("M{} {}L{} {}", n(*x1), n(*y1), n(*x2), n(*y2));
                svg.line_c(&d, 2.6, OUTLINE);
            }
        }
    }
}
