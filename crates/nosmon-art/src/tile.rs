//! Tiles many rendered SVGs into one contact-sheet PNG.

use resvg::tiny_skia::{Color, Paint, Pixmap, PixmapPaint, Rect, Transform};

use crate::png::{render_pixmap, PngError};

/// Renders every SVG at `cell` px and lays them out `cols` wide on a light
/// background with a 1px grid gap.
pub fn tile_png(svgs: &[String], cols: usize, cell: u32) -> Result<Vec<u8>, PngError> {
    let cols = cols.max(1);
    let rows = svgs.len().div_ceil(cols).max(1);
    let gap = 2;
    let w = cols as u32 * (cell + gap) + gap;
    let h = rows as u32 * (cell + gap) + gap;
    let mut sheet = Pixmap::new(w, h).ok_or(PngError::Pixmap(w.max(h)))?;
    sheet.fill(Color::from_rgba8(220, 214, 222, 255));
    let mut bg = Paint::default();
    bg.set_color_rgba8(255, 252, 246, 255);
    for (i, svg) in svgs.iter().enumerate() {
        let x = gap + (i % cols) as u32 * (cell + gap);
        let y = gap + (i / cols) as u32 * (cell + gap);
        if let Some(r) = Rect::from_xywh(x as f32, y as f32, cell as f32, cell as f32) {
            sheet.fill_rect(r, &bg, Transform::identity(), None);
        }
        let p = render_pixmap(svg, cell)?;
        sheet.draw_pixmap(
            x as i32,
            y as i32,
            p.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    sheet
        .encode_png()
        .map_err(|e| PngError::Encode(e.to_string()))
}
