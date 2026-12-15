//! Path builder that maps local coordinates through a scale + offset, so
//! body shapes can be stretched by the build without distorting arcs.

use crate::svg::n;

#[derive(Debug, Clone, Copy)]
pub struct Xf {
    pub ox: f32,
    pub oy: f32,
    pub sx: f32,
    pub sy: f32,
}

impl Xf {
    pub fn new(ox: f32, oy: f32, sx: f32, sy: f32) -> Self {
        Xf { ox, oy, sx, sy }
    }

    pub fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + x * self.sx, self.oy + y * self.sy)
    }
}

pub struct PathB {
    xf: Xf,
    d: String,
}

impl PathB {
    pub fn new(xf: Xf) -> Self {
        PathB {
            xf,
            d: String::new(),
        }
    }

    fn pt(&mut self, x: f32, y: f32) {
        let (a, b) = self.xf.p(x, y);
        self.d.push_str(&n(a));
        self.d.push(' ');
        self.d.push_str(&n(b));
        self.d.push(' ');
    }

    pub fn m(mut self, x: f32, y: f32) -> Self {
        self.d.push('M');
        self.pt(x, y);
        self
    }

    pub fn l(mut self, x: f32, y: f32) -> Self {
        self.d.push('L');
        self.pt(x, y);
        self
    }

    pub fn q(mut self, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        self.d.push('Q');
        self.pt(cx, cy);
        self.pt(x, y);
        self
    }

    pub fn c(mut self, c1: (f32, f32), c2: (f32, f32), x: f32, y: f32) -> Self {
        self.d.push('C');
        self.pt(c1.0, c1.1);
        self.pt(c2.0, c2.1);
        self.pt(x, y);
        self
    }

    /// Ellipse approximated by four cubic curves (k = 0.5523).
    pub fn ellipse(self, cx: f32, cy: f32, rx: f32, ry: f32) -> Self {
        let k = 0.5523;
        self.m(cx, cy - ry)
            .c((cx + rx * k, cy - ry), (cx + rx, cy - ry * k), cx + rx, cy)
            .c((cx + rx, cy + ry * k), (cx + rx * k, cy + ry), cx, cy + ry)
            .c((cx - rx * k, cy + ry), (cx - rx, cy + ry * k), cx - rx, cy)
            .c((cx - rx, cy - ry * k), (cx - rx * k, cy - ry), cx, cy - ry)
            .z()
    }

    pub fn z(mut self) -> Self {
        self.d.push('Z');
        self
    }

    pub fn done(self) -> String {
        self.d.trim_end().to_string()
    }
}

/// Identity transform: local coordinates are SVG coordinates.
pub const ID: Xf = Xf {
    ox: 0.0,
    oy: 0.0,
    sx: 1.0,
    sy: 1.0,
};

/// Shortcut for building a path in untransformed coordinates.
pub fn pb() -> PathB {
    PathB::new(ID)
}
