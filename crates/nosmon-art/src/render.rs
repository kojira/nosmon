//! Assembles the full SVG for one creature.

use crate::genome::{AdultFrame, ElderTrait, Genome, Legs, Tail};
use crate::model::{Build, Stage, Types};
use crate::palette::{palette, Palette, STROKE};
use crate::parts::anchors::Anchors;
use crate::parts::types::{self as ornaments, Layer};
use crate::parts::{body, ears, egg, elder, face, limbs, pattern, tail};
use crate::svg::{n, Svg};

/// Canvas size of the SVG viewBox.
pub const VIEW: f32 = 256.0;

/// Renders a creature as a self-contained SVG string (no external assets).
/// `warmth` (0..=100) only affects the egg (crack count).
pub fn render_svg(genome: &Genome, stage: Stage, build: Build, types: Types, warmth: u8) -> String {
    let pal = palette(genome, stage, types);
    let mut svg = Svg::default();
    svg.raw(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {v} {v}" width="{v}" height="{v}">"#,
        v = n(VIEW)
    ));
    match stage {
        Stage::Egg => {
            ground_shadow(&mut svg, 128.0, 226.0, 60.0);
            let (cx, cy, rx, ry) = egg::shell_geom(genome.shell_shape);
            let a = body::egg(cx, cy, rx, ry);
            ornaments::draw(
                &mut svg,
                Layer::Back,
                types,
                stage,
                &a,
                ornament_pick(genome),
            );
            egg::draw(
                &mut svg,
                genome.shell_shape,
                genome.shell_pattern,
                &pal,
                warmth,
            );
            ornaments::draw(
                &mut svg,
                Layer::Front,
                types,
                stage,
                &a,
                ornament_pick(genome),
            );
        }
        Stage::Larva => {
            let a = body::larva(genome.larva_shape);
            ground_shadow(&mut svg, a.face.0, a.ground + 4.0, a.half_w * 0.8);
            creature(&mut svg, genome, &a, &pal, None, false, types, stage);
        }
        Stage::Adult | Stage::Elder => {
            let frame = genome.adult_frame(build);
            let a = body::adult(frame.body, build);
            ground_shadow(&mut svg, 128.0, a.ground + 4.0, a.half_w * 0.85);
            let elder = stage == Stage::Elder;
            creature(&mut svg, genome, &a, &pal, Some(frame), elder, types, stage);
        }
    }
    svg.raw("</svg>");
    svg.buf
}

fn ground_shadow(svg: &mut Svg, cx: f32, y: f32, rx: f32) {
    svg.ellipse(cx, y, rx, 8.0, "#00000022", false);
}

/// Draws a hatched creature. `frame` is `None` for larvae (no limbs).
#[allow(clippy::too_many_arguments)]
fn creature(
    svg: &mut Svg,
    g: &Genome,
    a: &Anchors,
    pal: &Palette,
    frame: Option<AdultFrame>,
    elder: bool,
    types: Types,
    stage: Stage,
) {
    let pick = ornament_pick(g);
    ornaments::draw(svg, Layer::Back, types, stage, a, pick);
    if let Some(f) = frame {
        if g.tail != Tail::None && f.legs != Legs::TailOnly {
            tail::draw(svg, g.tail, a, pal);
        }
        if f.legs == Legs::TailOnly {
            tail::draw_tail_only(svg, a, pal);
        }
        if limbs::arms_behind(f.arms) {
            limbs::draw_arms(svg, f.arms, a, pal);
        }
        if !limbs::legs_in_front(f.legs) {
            limbs::draw_legs(svg, f.legs, a, pal);
        }
    }
    ears::draw_back(svg, g.ears, a, pal);
    let body = pal.body.hex();
    // Each body path is filled, decorated inside its own clip, then outlined,
    // so stacked shapes (snowman) overlap cleanly.
    for (i, d) in a.body_paths.iter().enumerate() {
        svg.fill(d, &body);
        svg.raw(&format!(
            r#"<clipPath id="body{i}"><path d="{d}"/></clipPath><g clip-path="url(#body{i})">"#
        ));
        pattern::draw(svg, g.pattern, a, pal);
        if i == 0 && frame.is_some() {
            if let Some(((bx, by), (rx, ry))) = a.belly {
                svg.ellipse(bx, by, rx, ry, &pal.belly.hex(), false);
            }
        }
        // Soft shade on the lower right for volume.
        svg.ellipse(
            a.head_c.0 + a.half_w * 0.9,
            a.ground,
            a.half_w * 0.6,
            a.half_w * 0.9,
            "#00000012",
            false,
        );
        svg.raw("</g>");
        svg.line(d, STROKE);
    }
    if let Some(f) = frame {
        if limbs::legs_in_front(f.legs) {
            limbs::draw_legs(svg, f.legs, a, pal);
        }
        if !limbs::arms_behind(f.arms) {
            limbs::draw_arms(svg, f.arms, a, pal);
        }
    }
    ornaments::draw(svg, Layer::Front, types, stage, a, pick);
    let bushy = elder && g.elder_trait == ElderTrait::BushyBrows;
    face::draw(svg, g, a, pal, bushy);
    ears::draw_front(svg, g.ears, a, pal);
    if elder {
        elder::draw(svg, g.elder_trait, a);
    }
}

/// Which of the three element ornaments a creature shows first.
fn ornament_pick(g: &Genome) -> usize {
    (g.seed % 3) as usize
}
