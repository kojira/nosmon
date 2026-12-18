//! Elder extras: white beard, cane (bushy brows and faded colour are applied
//! by the face and palette modules). The beard is drawn before the face and
//! starts below the mouth, so the mouth always stays visible.

use crate::genome::ElderTrait;
use crate::palette::{OUTLINE, STROKE};
use crate::parts::anchors::Anchors;
use crate::parts::face::{FACE_DROP, FACE_GROW};
use crate::parts::mouth::MY;
use crate::svg::{n, Svg};

/// Face-local y where the beard starts: below every mouth's lower lip, even
/// with the mouth drawn enlarged around `MY`.
pub const BEARD_TOP: f32 = MY + 14.0;

/// Parts that go under the face (beard).
pub fn draw_under_face(svg: &mut Svg, t: ElderTrait, a: &Anchors) {
    if t == ElderTrait::Beard {
        let s = a.face_scale;
        let (x, y) = (a.face.0, a.face.1 + (FACE_DROP + BEARD_TOP * FACE_GROW) * s);
        let d = format!(
            "M{} {}Q{} {} {} {}Q{} {} {} {}Z",
            n(x - 18.0 * s),
            n(y),
            n(x - 14.0 * s),
            n(y + 30.0 * s),
            n(x),
            n(y + 34.0 * s),
            n(x + 14.0 * s),
            n(y + 30.0 * s),
            n(x + 18.0 * s),
            n(y)
        );
        svg.path(&d, "#f8f6f2");
    }
}

/// Parts that go over everything (cane).
pub fn draw_over_face(svg: &mut Svg, t: ElderTrait, a: &Anchors) {
    match t {
        ElderTrait::Cane => {
            let x = a.torso_c.0 - a.half_w - 6.0;
            let top = a.ground - 70.0;
            let d = format!(
                "M{} {}V{}Q{} {} {} {}",
                n(x),
                n(a.ground + 4.0),
                n(top),
                n(x),
                n(top - 14.0),
                n(x + 12.0),
                n(top - 10.0)
            );
            svg.line_c(&d, 5.0 + STROKE, OUTLINE);
            svg.line_c(&d, 5.0, "#a8743e");
        }
        ElderTrait::Beard | ElderTrait::BushyBrows | ElderTrait::Faded => {}
    }
}
