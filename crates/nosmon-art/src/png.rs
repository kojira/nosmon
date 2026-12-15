//! SVG → PNG rasterisation with resvg / tiny-skia.

use resvg::{tiny_skia, usvg};

/// Supported output sizes in pixels.
pub const SIZES: [u32; 2] = [512, 128];

#[derive(Debug)]
pub enum PngError {
    Parse(String),
    Pixmap(u32),
    Encode(String),
}

impl std::fmt::Display for PngError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PngError::Parse(e) => write!(f, "svg parse error: {e}"),
            PngError::Pixmap(s) => write!(f, "cannot allocate {s}px pixmap"),
            PngError::Encode(e) => write!(f, "png encode error: {e}"),
        }
    }
}

impl std::error::Error for PngError {}

/// Rasterises `svg` into a premultiplied pixmap of `size`×`size`.
pub fn render_pixmap(svg: &str, size: u32) -> Result<tiny_skia::Pixmap, PngError> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())
        .map_err(|e| PngError::Parse(e.to_string()))?;
    let mut pixmap = tiny_skia::Pixmap::new(size, size).ok_or(PngError::Pixmap(size))?;
    let s = tree.size();
    let scale = size as f32 / s.width().max(s.height());
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap)
}

/// Rasterises `svg` to PNG bytes at `size`×`size` (use 512 or 128).
pub fn render_png(svg: &str, size: u32) -> Result<Vec<u8>, PngError> {
    render_pixmap(svg, size)?
        .encode_png()
        .map_err(|e| PngError::Encode(e.to_string()))
}
