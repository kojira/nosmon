//! Tiny SVG string builder. Numbers are printed with one decimal so output is
//! stable across platforms.

use std::fmt::Write;

use crate::palette::{DETAIL_SCALE, OUTLINE, STROKE};

/// Formats a coordinate with at most one decimal place.
pub fn n(v: f32) -> String {
    let r = (v * 10.0).round() / 10.0;
    if r == r.trunc() {
        format!("{}", r as i32)
    } else {
        format!("{r:.1}")
    }
}

#[derive(Default)]
pub struct Svg {
    pub buf: String,
}

impl Svg {
    pub fn raw(&mut self, s: &str) {
        self.buf.push_str(s);
    }

    /// Outlined filled shape using the shared outline colour.
    pub fn path(&mut self, d: &str, fill: &str) {
        let _ = write!(
            self.buf,
            r#"<path d="{d}" fill="{fill}" stroke="{OUTLINE}" stroke-width="{}" stroke-linejoin="round" stroke-linecap="round"/>"#,
            n(STROKE)
        );
    }

    /// Filled shape with no outline.
    pub fn fill(&mut self, d: &str, fill: &str) {
        let _ = write!(self.buf, r#"<path d="{d}" fill="{fill}"/>"#);
    }

    /// Stroke-only line in the outline colour. `width` is scaled by
    /// [`DETAIL_SCALE`].
    pub fn line(&mut self, d: &str, width: f32) {
        let _ = write!(
            self.buf,
            r#"<path d="{d}" fill="none" stroke="{OUTLINE}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"#,
            n(width * DETAIL_SCALE)
        );
    }

    /// Stroke-only line in an arbitrary colour.
    pub fn line_c(&mut self, d: &str, width: f32, color: &str) {
        let _ = write!(
            self.buf,
            r#"<path d="{d}" fill="none" stroke="{color}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"#,
            n(width)
        );
    }

    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, fill: &str, outlined: bool) {
        let _ = write!(
            self.buf,
            r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{fill}""#,
            n(cx),
            n(cy),
            n(rx),
            n(ry)
        );
        if outlined {
            let _ = write!(
                self.buf,
                r#" stroke="{OUTLINE}" stroke-width="{}""#,
                n(STROKE)
            );
        }
        self.buf.push_str("/>");
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, fill: &str, outlined: bool) {
        self.ellipse(cx, cy, r, r, fill, outlined);
    }

    pub fn open_group(&mut self, transform: &str) {
        let _ = write!(self.buf, r#"<g transform="{transform}">"#);
    }

    pub fn close_group(&mut self) {
        self.buf.push_str("</g>");
    }
}

/// Closed ellipse path, handy as a clip outline.
pub fn ellipse_d(cx: f32, cy: f32, rx: f32, ry: f32) -> String {
    format!(
        "M{} {}A{} {} 0 1 0 {} {}A{} {} 0 1 0 {} {}Z",
        n(cx - rx),
        n(cy),
        n(rx),
        n(ry),
        n(cx + rx),
        n(cy),
        n(rx),
        n(ry),
        n(cx - rx),
        n(cy)
    )
}
