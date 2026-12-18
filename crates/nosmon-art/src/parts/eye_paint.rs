//! Shared painting for the cute eye: a tall egg with a gradient iris that
//! brightens toward the bottom, two white highlights and a soft lower
//! reflection. Optional upper lid and lash line give each kind its mood.

use crate::palette::{Palette, Rgb};
use crate::svg::{n, Svg};

pub const W: &str = "#ffffff";
/// Rim around the iris: a deeper shade of the outline brown.
const RIM: &str = "#5a3426";
/// Every cute eye is drawn this much larger than its kind's base size.
const GROW: f32 = 1.34;
/// Id of the iris gradient written by [`iris_defs`].
const IRIS: &str = "eyeIris";

/// Iris colours (top, bottom): a deep warm brown on top that lightens toward
/// a reddish brown with a hint of the body colour at the bottom.
pub fn iris_colors(pal: &Palette) -> (Rgb, Rgb) {
    let top = pal.body.darken(0.7).mix(Rgb::from_hex(0x4a2a1e), 0.75);
    let bottom = pal.body.darken(0.3).mix(Rgb::from_hex(0xb0705a), 0.6);
    (top, bottom)
}

/// One vertical gradient shared by every eye of the face.
pub fn iris_defs(svg: &mut Svg, pal: &Palette) {
    let (top, bottom) = iris_colors(pal);
    svg.raw(&format!(
        r#"<defs><linearGradient id="{IRIS}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{t}"/><stop offset="0.4" stop-color="{t}"/><stop offset="1" stop-color="{b}"/></linearGradient></defs>"#,
        t = top.hex(),
        b = bottom.hex()
    ));
}

/// Upper lid drawn over the eye (sleepy or relaxed looks).
#[derive(Debug, Clone, Copy)]
pub struct Lid {
    /// Fraction of the eye height covered from the top.
    pub cover: f32,
    /// How far the lid edge sags in the middle, in eye heights (negative
    /// arches it up so the eye stays soft instead of worried).
    pub bow: f32,
    /// Fill colour (the body colour, so the lid reads as skin).
    pub skin: Rgb,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EyeStyle {
    /// Thicker stroke along the upper edge (lash line).
    pub lash: bool,
    /// Little lash flick at the outer corner (`side` gives the direction).
    pub flick: bool,
    /// Star-shaped main highlight instead of a round one.
    pub star: bool,
}

/// Big cute eye centred at (x, y). `side` is -1 for the left eye, 1 for the
/// right (0 for a single eye).
#[allow(clippy::too_many_arguments)]
pub fn cute_eye(
    svg: &mut Svg,
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
    side: f32,
    style: EyeStyle,
    lid: Option<Lid>,
) {
    let (rx, ry) = (rx * GROW, ry * GROW);
    // No white: a thin dark rim around a deep iris that fills the eye.
    svg.ellipse(x, y, rx, ry, RIM, false);
    svg.ellipse(x, y, rx - 1.4, ry - 1.4, &format!("url(#{IRIS})"), false);
    // Soft light glowing up from the bottom of the iris.
    svg.ellipse(x, y + ry * 0.55, rx * 0.62, ry * 0.26, "#ffffff40", false);
    let mut hy = y - ry * 0.36;
    if let Some(l) = lid {
        let edge = y - ry + 2.0 * ry * l.cover;
        let d = format!(
            "M{} {}H{}V{}Q{} {} {} {}Z",
            n(x - rx - 2.0),
            n(y - ry - 3.0),
            n(x + rx + 2.0),
            n(edge),
            n(x),
            n(edge + ry * l.bow),
            n(x - rx - 2.0),
            n(edge)
        );
        svg.fill(&d, &l.skin.hex());
        let lid_line = format!(
            "M{} {}Q{} {} {} {}",
            n(x - rx - 1.0),
            n(edge + 0.5),
            n(x),
            n(edge + ry * l.bow + 0.5),
            n(x + rx + 1.0),
            n(edge + 0.5)
        );
        svg.line(&lid_line, 3.0);
        hy = hy.max(edge + ry * l.bow.max(0.0) + ry * 0.3);
    } else if style.lash {
        let d = format!(
            "M{} {}Q{} {} {} {}",
            n(x - rx * 0.95),
            n(y - ry * 0.35),
            n(x),
            n(y - ry * 1.32),
            n(x + rx * 0.95),
            n(y - ry * 0.35)
        );
        svg.line(&d, 3.0);
    }
    if style.flick && side != 0.0 {
        let ox = x + side * rx * 0.9;
        let oy = y - ry * 0.45;
        let d = format!(
            "M{} {}q{} {} {} {}",
            n(ox),
            n(oy),
            n(side * 3.0),
            n(-1.5),
            n(side * 4.5),
            n(-5.0)
        );
        svg.line(&d, 2.5);
    }
    // One big highlight up and left, two small ones down and right.
    let hx = x - rx * 0.3;
    if style.star {
        svg.fill(&crate::parts::shapes::star_d(hx, hy, rx * 0.62), W);
    } else {
        svg.ellipse(hx, hy, rx * 0.4, ry * 0.3, W, false);
    }
    svg.circle(x + rx * 0.4, y + ry * 0.18, rx * 0.16, W, false);
    svg.circle(x - rx * 0.05, y + ry * 0.48, rx * 0.09, "#ffffffcc", false);
}

/// Smiling arc eye (∩) or caret (^) eye.
pub fn smile_eye(svg: &mut Svg, x: f32, y: f32, caret: bool) {
    let d = if caret {
        format!(
            "M{} {}L{} {}L{} {}",
            n(x - 8.0),
            n(y + 4.0),
            n(x),
            n(y - 4.0),
            n(x + 8.0),
            n(y + 4.0)
        )
    } else {
        format!(
            "M{} {}Q{} {} {} {}",
            n(x - 9.0),
            n(y + 4.0),
            n(x),
            n(y - 10.0),
            n(x + 9.0),
            n(y + 4.0)
        )
    };
    svg.line(&d, 4.5);
}
