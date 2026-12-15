//! Ostrich lineage silhouette: long neck, small head, fluffy round torso on
//! two long legs. Also the larva "hint" shape (a short neck starting to show).
//!
//! Body paths are ordered neck, torso, head so the torso hides the neck root
//! and the head hides the neck tip.

use crate::genome::{Genome, NeckLength, Plumage};
use crate::geom::pb;
use crate::model::Build;
use crate::parts::anchors::Anchors;

/// Ground line; lower than the standard adult so the neck fits the canvas.
pub const GROUND: f32 = 224.0;
/// Vertical length of the legs, ground to torso bottom.
pub const LEG_LEN: f32 = 40.0;
const TORSO_RY: f32 = 30.0;
const HEAD_R: (f32, f32) = (26.0, 25.0);
/// Face parts are drawn at this fraction of the standard size.
const FACE_SCALE: f32 = 0.5;
/// Head ornaments shrink to fit the small head.
const HEAD_ORNAMENT_SCALE: f32 = 0.6;

/// Visible neck length between torso top and head bottom.
pub fn neck_len(n: NeckLength) -> f32 {
    match n {
        NeckLength::Short => 12.0,
        NeckLength::Mid => 22.0,
        NeckLength::Long => 32.0,
    }
}

/// Torso half-width before the build stretch.
pub fn torso_rx(p: Plumage) -> f32 {
    match p {
        Plumage::Sparse => 48.0,
        Plumage::Fluffy => 54.0,
        Plumage::Lush => 60.0,
    }
}

/// (bump count, bump depth) of the scalloped torso outline.
pub fn scallops(p: Plumage) -> (usize, f32) {
    match p {
        Plumage::Sparse => (10, 0.05),
        Plumage::Fluffy => (14, 0.09),
        Plumage::Lush => (18, 0.12),
    }
}

/// Closed ellipse with outward feather bumps.
pub fn scallop_d(cx: f32, cy: f32, rx: f32, ry: f32, bumps: usize, depth: f32) -> String {
    let pt = |t: f32, k: f32| (cx + rx * k * t.sin(), cy - ry * k * t.cos());
    let step = std::f32::consts::TAU / bumps as f32;
    let (x0, y0) = pt(0.0, 1.0);
    let mut p = pb().m(x0, y0);
    for i in 0..bumps {
        let t = i as f32 * step;
        let (qx, qy) = pt(t + step * 0.5, 1.0 + depth * 2.0);
        let (x, y) = pt(t + step, 1.0);
        p = p.q(qx, qy, x, y);
    }
    p.z().done()
}

/// Tapered neck from the torso centre up to the head centre.
pub fn neck_d(x: f32, base_y: f32, top_y: f32, base_hw: f32, top_hw: f32) -> String {
    let mid = (base_y + top_y) * 0.5;
    pb().m(x - base_hw, base_y)
        .q(x - top_hw - 2.0, mid, x - top_hw, top_y)
        .l(x + top_hw, top_y)
        .q(x + top_hw + 2.0, mid, x + base_hw, base_y)
        .z()
        .done()
}

/// Adult / elder ostrich anchors.
pub fn adult(g: &Genome, build: Build) -> Anchors {
    let cx = 128.0;
    let rx = torso_rx(g.plumage) * build.aspect().0;
    let bottom = GROUND - LEG_LEN;
    let ty = bottom - TORSO_RY;
    let top = ty - TORSO_RY;
    let hy = top - neck_len(g.neck) - HEAD_R.1;
    let (bumps, depth) = scallops(g.plumage);
    let torso = scallop_d(cx, ty, rx, TORSO_RY, bumps, depth);
    let neck = neck_d(cx, ty, hy, 13.0, 9.0);
    let head = pb().ellipse(cx, hy, HEAD_R.0, HEAD_R.1).done();
    Anchors {
        body_paths: vec![neck, torso, head],
        face: (cx, hy + 1.0),
        face_scale: FACE_SCALE,
        head_c: (cx, hy),
        head_r: HEAD_R,
        torso_c: (cx, ty),
        torso_bottom: bottom,
        head_ornament_scale: HEAD_ORNAMENT_SCALE,
        shoulders: [(cx - rx * 0.78, ty - 8.0), (cx + rx * 0.78, ty - 8.0)],
        hips: [(cx - 16.0, bottom - 6.0), (cx + 16.0, bottom - 6.0)],
        tail: (cx + rx * 0.8, ty - TORSO_RY * 0.3),
        ground: GROUND,
        half_w: rx,
        belly: Some(((cx, ty + 10.0), (rx * 0.5, TORSO_RY * 0.55))),
    }
}

/// Larva with a short neck showing: the blob sinks into a low body and the
/// face moves up onto a round head.
pub fn larva_hint(larva: &Anchors) -> Anchors {
    let cx = 128.0;
    let g = larva.ground;
    let (rx, ry) = (larva.half_w * 0.92, 36.0);
    let ty = g - ry;
    let head_r = (42.0, 38.0);
    // A short visible neck between body top and head bottom.
    let hy = ty - ry - 10.0 - head_r.1;
    let body = pb().ellipse(cx, ty, rx, ry).done();
    let neck = neck_d(cx, ty, hy, 22.0, 18.0);
    let head = pb().ellipse(cx, hy, head_r.0, head_r.1).done();
    Anchors {
        body_paths: vec![neck, body, head],
        face: (cx, hy + 2.0),
        face_scale: 0.72,
        head_c: (cx, hy),
        head_r,
        torso_c: (cx, ty),
        torso_bottom: g,
        head_ornament_scale: 0.8,
        shoulders: [(cx - rx, ty); 2],
        hips: [(cx - rx * 0.4, g); 2],
        tail: (cx + rx * 0.9, ty),
        ground: g,
        half_w: rx,
        belly: None,
    }
}
