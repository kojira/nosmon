//! Assembles the full SVG for one creature.

use crate::creature::{self, Frame};
use crate::genome::Genome;
use crate::model::{Build, Lineage, Stage, Types};
use crate::palette::{palette, OUTLINE};
use crate::parts::anchors::Anchors;
use crate::parts::face::{FACE_DROP, FACE_GROW};
use crate::parts::ornament_plan::plan;
use crate::parts::types::{self as ornaments, Layer};
use crate::parts::{body, egg, mouth, ostrich};
use crate::svg::{n, Svg};

/// Canvas size of the SVG viewBox.
pub const VIEW: f32 = 256.0;

/// Renders a creature as a self-contained SVG string (no external assets).
///
/// - `lineage` only changes adults and elders (it is decided at adulthood).
/// - `warmth` (0..=100) only affects the egg (crack count).
/// - `hint` only affects larvae: when true the larva shows the first sign of
///   the ostrich line (a short neck).
pub fn render_svg(
    genome: &Genome,
    stage: Stage,
    build: Build,
    lineage: Lineage,
    types: Types,
    warmth: u8,
    hint: bool,
) -> String {
    let pal = palette(genome, stage);
    let mut svg = Svg::default();
    svg.raw(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {v} {v}" width="{v}" height="{v}">"#,
        v = n(VIEW)
    ));
    let pick = ornament_pick(genome);
    match stage {
        Stage::Egg => {
            ground_shadow(&mut svg, 128.0, 226.0, 60.0);
            let (cx, cy, rx, ry) = egg::shell_geom(genome.shell_shape);
            let a = body::egg(cx, cy, rx, ry);
            let p = plan(types, stage, pick, &[]);
            ornaments::draw(&mut svg, Layer::Back, &p, stage, &a);
            egg::draw(
                &mut svg,
                genome.shell_shape,
                genome.shell_pattern,
                &pal,
                warmth,
            );
            ornaments::draw(&mut svg, Layer::Front, &p, stage, &a);
        }
        Stage::Larva | Stage::Adult | Stage::Elder => {
            let (a, frame) = hatched(genome, stage, build, lineage, hint);
            if stage == Stage::Larva {
                ground_shadow(&mut svg, a.torso_c.0, a.ground + 4.0, a.half_w * 0.8);
            } else {
                ground_shadow(&mut svg, 128.0, a.ground + 4.0, a.half_w * 0.85);
            }
            creature::draw(&mut svg, genome, &a, &pal, frame, types, stage, pick);
        }
    }
    svg.raw("</svg>");
    // Every line of this creature, ornaments included, takes its own ink.
    svg.buf.replace(OUTLINE, &pal.ink.hex())
}

/// A pale pink-beige oval under the feet.
fn ground_shadow(svg: &mut Svg, cx: f32, y: f32, rx: f32) {
    svg.ellipse(cx, y, rx, 7.5, "#f2c9c0", false);
    svg.ellipse(cx, y, rx * 0.7, 5.0, "#eab8b0", false);
}

/// Which of the three element ornaments a creature shows first.
fn ornament_pick(g: &Genome) -> usize {
    (g.seed % 3) as usize
}

/// Anchors and limb frame of a hatched creature (larva, adult, elder).
fn hatched(
    g: &Genome,
    stage: Stage,
    build: Build,
    lineage: Lineage,
    hint: bool,
) -> (Anchors, Frame) {
    match (stage, lineage) {
        (Stage::Egg | Stage::Larva, _) => {
            let blob = body::larva(g.larva_shape);
            let a = if hint {
                ostrich::larva_hint(&blob)
            } else {
                blob
            };
            (a, Frame::Larva)
        }
        (_, Lineage::Standard) => {
            let f = g.adult_frame(build);
            (body::adult(f.body, build), Frame::Standard(f))
        }
        (_, Lineage::Ostrich) => (ostrich::adult(g, build), Frame::Ostrich),
    }
}

/// Where a creature's body sits in its own 256 canvas, for pictures that
/// put it into something (a bathtub) or put things on it (a backpack).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyFit {
    /// Body centre x.
    pub cx: f32,
    /// Lowest y that water may reach while the mouth stays visible: the
    /// torso centre, or a little under the mouth when that is lower.
    pub water_y: f32,
    /// Horizontal half-extent of the body.
    pub half_w: f32,
    /// Top of the head (ears and ornaments may stick out a little above).
    pub top: f32,
    /// Torso centre y.
    pub torso_y: f32,
    /// Ground line y.
    pub ground: f32,
    /// Face centre and face scale; `None` for the egg.
    pub face: Option<(f32, f32, f32)>,
}

/// [`BodyFit`] for the same inputs as [`render_svg`]. For the egg it is the
/// shell (the egg has no mouth; `water_y` is its middle).
pub fn body_fit(g: &Genome, stage: Stage, build: Build, lineage: Lineage, hint: bool) -> BodyFit {
    if stage == Stage::Egg {
        let (cx, cy, rx, ry) = egg::shell_geom(g.shell_shape);
        return BodyFit {
            cx,
            water_y: cy,
            half_w: rx,
            top: cy - ry,
            torso_y: cy,
            ground: cy + ry,
            face: None,
        };
    }
    let (a, _) = hatched(g, stage, build, lineage, hint);
    let under_mouth = a.face.1 + (FACE_DROP + (mouth::MY + 26.0) * FACE_GROW) * a.face_scale;
    BodyFit {
        cx: a.torso_c.0,
        water_y: a.torso_c.1.max(under_mouth),
        half_w: a.half_w,
        top: a.head_c.1 - a.head_r.1,
        torso_y: a.torso_c.1,
        ground: a.ground,
        face: Some((a.face.0, a.face.1, a.face_scale)),
    }
}
