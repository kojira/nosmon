//! Elder extras: white beard, cane (bushy brows and faded colour are applied
//! by the face and palette modules).

use crate::genome::ElderTrait;
use crate::parts::anchors::Anchors;
use crate::svg::{n, Svg};

pub fn draw(svg: &mut Svg, t: ElderTrait, a: &Anchors) {
    match t {
        ElderTrait::Beard => {
            let s = a.face_scale;
            let (x, y) = (a.face.0, a.face.1 + 26.0 * s);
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
        ElderTrait::Cane => {
            let x = a.head_c.0 - a.half_w - 6.0;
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
            svg.line_c(&d, 10.0, "#3b2f3a");
            svg.line_c(&d, 5.0, "#a8743e");
        }
        ElderTrait::BushyBrows | ElderTrait::Faded => {}
    }
}
