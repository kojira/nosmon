//! Anchor points shared between body shapes and the parts attached to them.

/// A point in the 256×256 canvas.
pub type Pt = (f32, f32);

/// Where every attachable part goes for one resolved body.
#[derive(Debug, Clone)]
pub struct Anchors {
    /// Closed body outline paths, drawn in order (snowman = bottom then head).
    /// Together they form the pattern clip.
    pub body_paths: Vec<String>,
    /// Centre of the face; face parts are drawn in a group translated here.
    pub face: Pt,
    /// Scale for face parts and ears (1.0 = nominal 50px face half-width).
    pub face_scale: f32,
    /// Ellipse approximating the head, used to seat ears and head ornaments.
    pub head_c: Pt,
    pub head_r: Pt,
    /// Centre of the torso, used for body-side ornaments. Equals `head_c`
    /// for one-piece bodies; differs when the head sits on a neck.
    pub torso_c: Pt,
    /// Lowest point of the torso. Equals `ground` unless the body stands on
    /// long legs.
    pub torso_bottom: f32,
    /// Extra scale for ornaments seated on the head (small heads get
    /// smaller head ornaments).
    pub head_ornament_scale: f32,
    /// Arm roots (left, right).
    pub shoulders: [Pt; 2],
    /// Leg roots (left, right).
    pub hips: [Pt; 2],
    /// Tail root (right side, behind body).
    pub tail: Pt,
    /// Ground line y.
    pub ground: f32,
    /// Horizontal half-extent of the body, for side ornaments.
    pub half_w: f32,
    /// Belly patch centre and radii, if the body shows a belly.
    pub belly: Option<(Pt, Pt)>,
}

impl Anchors {
    /// All body paths joined, for use as a clip path.
    pub fn body_d(&self) -> String {
        self.body_paths.join(" ")
    }

    /// Point on the head ellipse at `deg` degrees from straight up
    /// (negative = left side).
    pub fn head_point(&self, deg: f32) -> Pt {
        let a = deg.to_radians();
        (
            self.head_c.0 + self.head_r.0 * a.sin(),
            self.head_c.1 - self.head_r.1 * a.cos(),
        )
    }

    pub fn head_top(&self) -> Pt {
        self.head_point(0.0)
    }
}
