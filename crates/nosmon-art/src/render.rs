//! Assembles the full SVG for one creature.

use crate::creature::{self, Frame};
use crate::genome::Genome;
use crate::model::{Build, Lineage, Stage, Types};
use crate::palette::palette;
use crate::parts::anchors::Anchors;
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
    let pal = palette(genome, stage, types);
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
    svg.buf
}

fn ground_shadow(svg: &mut Svg, cx: f32, y: f32, rx: f32) {
    svg.ellipse(cx, y, rx, 8.0, "#00000022", false);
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
/// put it into something (a bathtub).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyFit {
    /// Body centre x.
    pub cx: f32,
    /// Lowest y that water may reach while the mouth stays visible: the
    /// torso centre, or a little under the mouth when that is lower.
    pub water_y: f32,
    /// Horizontal half-extent of the body.
    pub half_w: f32,
}

/// [`BodyFit`] for the same inputs as [`render_svg`]. The egg gets the
/// larva's fit (eggs are never drawn in a bath).
pub fn body_fit(g: &Genome, stage: Stage, build: Build, lineage: Lineage, hint: bool) -> BodyFit {
    let (a, _) = hatched(g, stage, build, lineage, hint);
    let under_mouth = a.face.1 + (mouth::MY + 26.0) * a.face_scale;
    BodyFit {
        cx: a.torso_c.0,
        water_y: a.torso_c.1.max(under_mouth),
        half_w: a.half_w,
    }
}
