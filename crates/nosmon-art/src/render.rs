//! Assembles the full SVG for one creature.

use crate::genome::Genome;
use crate::model::{Build, Stage, Types};
use crate::palette::{palette, Palette, STROKE};
use crate::parts::anchors::Anchors;
use crate::parts::{body, egg};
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
            egg::draw(&mut svg, genome.shell_shape, genome.shell_pattern, &pal, warmth);
        }
        Stage::Larva => {
            let a = body::larva(genome.larva_shape);
            ground_shadow(&mut svg, a.face.0, a.ground + 4.0, a.half_w * 0.8);
            creature(&mut svg, genome, &a, &pal);
        }
        Stage::Adult | Stage::Elder => {
            let frame = genome.adult_frame(build);
            let a = body::adult(frame.body, build);
            ground_shadow(&mut svg, 128.0, a.ground + 4.0, a.half_w * 0.85);
            creature(&mut svg, genome, &a, &pal);
        }
    }
    svg.raw("</svg>");
    svg.buf
}

fn ground_shadow(svg: &mut Svg, cx: f32, y: f32, rx: f32) {
    svg.ellipse(cx, y, rx, 8.0, "#00000022", false);
}

fn creature(svg: &mut Svg, _g: &Genome, a: &Anchors, pal: &Palette) {
    let body = pal.body.hex();
    for d in &a.body_paths {
        svg.path(d, &body);
    }
    svg.raw(&format!(r#"<clipPath id="body"><path d="{}"/></clipPath>"#, a.body_d()));
    svg.raw(r#"<g clip-path="url(#body)">"#);
    if let Some(((bx, by), (rx, ry))) = a.belly {
        svg.ellipse(bx, by, rx, ry, &pal.belly.hex(), false);
    }
    svg.raw("</g>");
    for d in &a.body_paths {
        svg.line(d, STROKE);
    }
}
