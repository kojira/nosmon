//! Body silhouettes for larva and adult stages, each with its anchor points.

use crate::genome::{BodyShape, LarvaShape};
use crate::geom::{pb, PathB, Xf};
use crate::model::Build;
use crate::parts::anchors::Anchors;

fn ellipse_anchors(cx: f32, cy: f32, rx: f32, ry: f32) -> Anchors {
    Anchors {
        body_paths: vec![pb().ellipse(cx, cy, rx, ry).done()],
        face: (cx, cy + ry * 0.05),
        face_scale: 1.0,
        head_c: (cx, cy),
        head_r: (rx, ry),
        torso_c: (cx, cy),
        torso_bottom: cy + ry,
        head_ornament_scale: 1.0,
        shoulders: [(cx - rx, cy + ry * 0.3); 2],
        hips: [(cx - rx * 0.4, cy + ry); 2],
        tail: (cx + rx * 0.9, cy + ry * 0.5),
        ground: cy + ry,
        half_w: rx,
        belly: None,
    }
}

/// Larva: a single round blob with no limbs.
pub fn larva(shape: LarvaShape) -> Anchors {
    match shape {
        LarvaShape::Round => ellipse_anchors(128.0, 146.0, 70.0, 66.0),
        LarvaShape::Wide => ellipse_anchors(128.0, 158.0, 84.0, 54.0),
        LarvaShape::Tall => ellipse_anchors(128.0, 140.0, 62.0, 74.0),
        LarvaShape::Drop => {
            let d = pb()
                .m(128.0, 66.0)
                .c((160.0, 92.0), (196.0, 128.0), 196.0, 160.0)
                .c((196.0, 196.0), (166.0, 212.0), 128.0, 212.0)
                .c((90.0, 212.0), (60.0, 196.0), 60.0, 160.0)
                .c((60.0, 128.0), (96.0, 92.0), 128.0, 66.0)
                .z()
                .done();
            Anchors {
                body_paths: vec![d],
                face: (128.0, 158.0),
                head_c: (128.0, 150.0),
                head_r: (60.0, 62.0),
                ..ellipse_anchors(128.0, 150.0, 68.0, 62.0)
            }
        }
        LarvaShape::Mochi => {
            let d = pb()
                .m(128.0, 84.0)
                .c((180.0, 84.0), (202.0, 140.0), 200.0, 180.0)
                .c((198.0, 206.0), (170.0, 212.0), 128.0, 212.0)
                .c((86.0, 212.0), (58.0, 206.0), 56.0, 180.0)
                .c((54.0, 140.0), (76.0, 84.0), 128.0, 84.0)
                .z()
                .done();
            Anchors {
                body_paths: vec![d],
                face: (128.0, 156.0),
                ..ellipse_anchors(128.0, 150.0, 70.0, 62.0)
            }
        }
        LarvaShape::Bean => {
            let d = pb()
                .m(124.0, 82.0)
                .c((172.0, 78.0), (204.0, 112.0), 200.0, 152.0)
                .c((196.0, 188.0), (172.0, 212.0), 128.0, 212.0)
                .c((84.0, 212.0), (56.0, 190.0), 56.0, 156.0)
                .c((56.0, 128.0), (70.0, 122.0), 74.0, 110.0)
                .c((80.0, 92.0), (98.0, 84.0), 124.0, 82.0)
                .z()
                .done();
            Anchors {
                body_paths: vec![d],
                face: (130.0, 152.0),
                ..ellipse_anchors(128.0, 148.0, 70.0, 64.0)
            }
        }
    }
}

/// Adult body origin: local (0, 0) maps here; local y = 60 is the ground.
const ORIGIN: (f32, f32) = (128.0, 136.0);

/// Local-space description of one adult body shape.
struct Local {
    paths: Vec<fn(PathB) -> PathB>,
    face: (f32, f32),
    face_scale: f32,
    head_c: (f32, f32),
    head_r: (f32, f32),
    shoulder: (f32, f32),
    hip: (f32, f32),
    half_w: f32,
}

fn local(shape: BodyShape) -> Local {
    let base = Local {
        paths: vec![],
        face: (0.0, -14.0),
        face_scale: 1.0,
        head_c: (0.0, -10.0),
        head_r: (58.0, 54.0),
        shoulder: (56.0, 12.0),
        hip: (28.0, 54.0),
        half_w: 62.0,
    };
    match shape {
        BodyShape::Round => Local {
            paths: vec![|p| p.ellipse(0.0, 0.0, 62.0, 60.0)],
            ..base
        },
        BodyShape::Drop => Local {
            paths: vec![|p| {
                p.m(0.0, -72.0)
                    .c((30.0, -50.0), (64.0, -10.0), 62.0, 18.0)
                    .c((60.0, 50.0), (32.0, 60.0), 0.0, 60.0)
                    .c((-32.0, 60.0), (-60.0, 50.0), -62.0, 18.0)
                    .c((-64.0, -10.0), (-30.0, -50.0), 0.0, -72.0)
                    .z()
            }],
            face: (0.0, 2.0),
            head_c: (0.0, -6.0),
            head_r: (50.0, 58.0),
            shoulder: (58.0, 22.0),
            ..base
        },
        BodyShape::Chubby => Local {
            paths: vec![|p| p.ellipse(0.0, 4.0, 72.0, 56.0)],
            face: (0.0, -8.0),
            head_c: (0.0, 0.0),
            head_r: (64.0, 54.0),
            shoulder: (66.0, 14.0),
            hip: (34.0, 54.0),
            half_w: 72.0,
            ..base
        },
        BodyShape::Slim => Local {
            paths: vec![|p| p.ellipse(0.0, -4.0, 50.0, 64.0)],
            face: (0.0, -20.0),
            face_scale: 0.82,
            head_c: (0.0, -16.0),
            head_r: (48.0, 52.0),
            shoulder: (46.0, 10.0),
            hip: (22.0, 54.0),
            half_w: 50.0,
        },
        BodyShape::Square => Local {
            paths: vec![|p| {
                p.m(-36.0, -64.0)
                    .l(36.0, -64.0)
                    .q(58.0, -64.0, 58.0, -42.0)
                    .l(58.0, 38.0)
                    .q(58.0, 60.0, 36.0, 60.0)
                    .l(-36.0, 60.0)
                    .q(-58.0, 60.0, -58.0, 38.0)
                    .l(-58.0, -42.0)
                    .q(-58.0, -64.0, -36.0, -64.0)
                    .z()
            }],
            face: (0.0, -18.0),
            head_c: (0.0, -14.0),
            head_r: (56.0, 52.0),
            shoulder: (58.0, 14.0),
            half_w: 58.0,
            ..base
        },
        BodyShape::Pear => Local {
            paths: vec![|p| {
                p.m(0.0, -66.0)
                    .c((36.0, -66.0), (46.0, -36.0), 46.0, -16.0)
                    .c((46.0, 4.0), (70.0, 18.0), 68.0, 36.0)
                    .c((66.0, 56.0), (40.0, 60.0), 0.0, 60.0)
                    .c((-40.0, 60.0), (-66.0, 56.0), -68.0, 36.0)
                    .c((-70.0, 18.0), (-46.0, 4.0), -46.0, -16.0)
                    .c((-46.0, -36.0), (-36.0, -66.0), 0.0, -66.0)
                    .z()
            }],
            face: (0.0, -24.0),
            face_scale: 0.82,
            head_c: (0.0, -26.0),
            head_r: (46.0, 40.0),
            shoulder: (50.0, 6.0),
            hip: (34.0, 54.0),
            half_w: 68.0,
        },
        BodyShape::Snowman => Local {
            paths: vec![|p| p.ellipse(0.0, 26.0, 58.0, 36.0), |p| {
                p.ellipse(0.0, -32.0, 46.0, 42.0)
            }],
            face: (0.0, -30.0),
            face_scale: 0.8,
            head_c: (0.0, -32.0),
            head_r: (46.0, 42.0),
            shoulder: (52.0, 14.0),
            hip: (30.0, 56.0),
            half_w: 58.0,
        },
        BodyShape::Gourd => Local {
            paths: vec![|p| {
                p.m(0.0, -78.0)
                    .c((28.0, -78.0), (46.0, -62.0), 46.0, -38.0)
                    .c((46.0, -18.0), (32.0, -12.0), 32.0, -4.0)
                    .c((32.0, 2.0), (62.0, 8.0), 62.0, 30.0)
                    .c((62.0, 52.0), (36.0, 60.0), 0.0, 60.0)
                    .c((-36.0, 60.0), (-62.0, 52.0), -62.0, 30.0)
                    .c((-62.0, 8.0), (-32.0, 2.0), -32.0, -4.0)
                    .c((-32.0, -12.0), (-46.0, -18.0), -46.0, -38.0)
                    .c((-46.0, -62.0), (-28.0, -78.0), 0.0, -78.0)
                    .z()
            }],
            face: (0.0, -38.0),
            face_scale: 0.8,
            head_c: (0.0, -38.0),
            head_r: (46.0, 40.0),
            shoulder: (52.0, 18.0),
            hip: (30.0, 56.0),
            half_w: 62.0,
        },
    }
}

/// Adult / elder body. The build stretches the frame (sturdy = wide,
/// nimble = tall) while face parts keep their proportions.
pub fn adult(shape: BodyShape, build: Build) -> Anchors {
    let (sx, sy) = build.aspect();
    let l = local(shape);
    let xf = Xf::new(ORIGIN.0, ORIGIN.1 + 60.0 * (1.0 - sy), sx, sy);
    let body_paths = l.paths.iter().map(|f| f(PathB::new(xf)).done()).collect();
    let face_scale = l.face_scale * sx.min(1.0);
    let hip_y = xf.p(0.0, l.hip.1).1;
    Anchors {
        body_paths,
        face: xf.p(l.face.0, l.face.1),
        face_scale,
        head_c: xf.p(l.head_c.0, l.head_c.1),
        head_r: (l.head_r.0 * sx, l.head_r.1 * sy),
        torso_c: xf.p(l.head_c.0, l.head_c.1),
        torso_bottom: xf.p(0.0, 60.0).1,
        head_ornament_scale: 1.0,
        shoulders: [
            xf.p(-l.shoulder.0, l.shoulder.1),
            xf.p(l.shoulder.0, l.shoulder.1),
        ],
        hips: [xf.p(-l.hip.0, l.hip.1), xf.p(l.hip.0, l.hip.1)],
        tail: xf.p(l.half_w * 0.85, 34.0),
        ground: xf.p(0.0, 60.0).1,
        half_w: l.half_w * sx,
        belly: Some((
            xf.p(0.0, 30.0),
            (
                l.half_w * sx * 0.55,
                (hip_y - xf.p(0.0, 30.0).1).max(14.0) + 8.0,
            ),
        )),
    }
}

/// Anchors around an egg, used only to seat element ornaments.
pub fn egg(cx: f32, cy: f32, rx: f32, ry: f32) -> Anchors {
    ellipse_anchors(cx, cy, rx, ry)
}
