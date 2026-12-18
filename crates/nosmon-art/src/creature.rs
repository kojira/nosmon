//! Draws a hatched creature (larva, adult, elder) for any lineage.

use crate::genome::{AdultFrame, Arms, ElderTrait, Genome, Legs, Tail};
use crate::model::{Stage, Types};
use crate::palette::{Palette, OUTLINE, STROKE};
use crate::parts::anchors::Anchors;
use crate::parts::ornament_plan::{plan, Slot};
use crate::parts::ostrich_parts::{self as ostrich, ELDER_WHITE};
use crate::parts::types::{self as ornaments, Layer};
use crate::parts::{ears, elder, face, limbs, pattern, tail};
use crate::svg::{n, Svg};

/// Limbs to draw around the body.
#[derive(Debug, Clone, Copy)]
pub enum Frame {
    /// No limbs (larva, including the ostrich hint).
    Larva,
    Standard(AdultFrame),
    /// Long legs, small wings and plume from the genome's ostrich genes.
    Ostrich,
}

impl Frame {
    /// Index of the body path that carries the belly patch.
    fn belly_path(self) -> Option<usize> {
        match self {
            Frame::Larva => None,
            Frame::Standard(_) => Some(0),
            // neck, torso, head
            Frame::Ostrich => Some(1),
        }
    }
}

/// Slots the creature fills itself, so ornaments do not pile on them.
fn reserved(g: &Genome, frame: Frame, elder: bool) -> Vec<Slot> {
    let mut v = vec![];
    if elder && g.elder_trait == ElderTrait::Cane {
        v.push(Slot::LowL);
    }
    match frame {
        Frame::Standard(f) if f.arms == Arms::Wings => v.push(Slot::Wrap),
        // The plume is the ostrich's tail and always shows.
        Frame::Ostrich => v.push(Slot::BackR),
        _ => {}
    }
    v
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    svg: &mut Svg,
    g: &Genome,
    a: &Anchors,
    pal: &Palette,
    frame: Frame,
    types: Types,
    stage: Stage,
    pick: usize,
) {
    let elder = stage == Stage::Elder;
    let p = plan(types, stage, pick, &reserved(g, frame, elder));
    ornaments::draw(svg, Layer::Back, &p, stage, a);
    match frame {
        Frame::Larva => {}
        Frame::Standard(f) => {
            // An element tail ornament (BackR) replaces the genome tail.
            let show_tail = !p.uses(Slot::BackR);
            if show_tail && g.tail != Tail::None && f.legs != Legs::TailOnly {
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
        Frame::Ostrich => {
            ostrich::plume(svg, g.plumage, a, pal);
            ostrich::legs(svg, g.leg_thickness, a, pal);
        }
    }
    ears::draw_back(svg, g.ears, a, pal);
    let white_neck = elder && matches!(frame, Frame::Ostrich);
    body_paths(svg, g, a, pal, frame, white_neck);
    match frame {
        Frame::Larva => {}
        Frame::Standard(f) => {
            if limbs::legs_in_front(f.legs) {
                limbs::draw_legs(svg, f.legs, a, pal);
            }
            if !limbs::arms_behind(f.arms) {
                limbs::draw_arms(svg, f.arms, a, pal);
            }
        }
        Frame::Ostrich => {
            ostrich::wings(svg, g.plumage, a, pal);
            if elder {
                ostrich::ruff(svg, a);
            }
        }
    }
    ornaments::draw(svg, Layer::Front, &p, stage, a);
    // The beard goes under the face so the mouth is never covered.
    let ostrich_line = matches!(frame, Frame::Ostrich);
    if elder && !ostrich_line {
        elder::draw_under_face(svg, g.elder_trait, a);
    }
    let bushy = elder && g.elder_trait == ElderTrait::BushyBrows;
    face::draw(svg, g, a, pal, bushy);
    ears::draw_front(svg, g.ears, a, pal);
    if elder {
        elder::draw_over_face(svg, g.elder_trait, a);
    }
}

/// Each body path is filled, decorated inside its own clip, then outlined,
/// so stacked shapes (snowman, neck + torso + head) overlap cleanly. With
/// `white_neck` the first path (the ostrich neck) is plain white.
fn body_paths(
    svg: &mut Svg,
    g: &Genome,
    a: &Anchors,
    pal: &Palette,
    frame: Frame,
    white_neck: bool,
) {
    let body = pal.body.hex();
    for (i, d) in a.body_paths.iter().enumerate() {
        if white_neck && i == 0 {
            svg.path(d, ELDER_WHITE);
            continue;
        }
        svg.fill(d, &body);
        svg.raw(&format!(
            r#"<clipPath id="body{i}"><path d="{d}"/></clipPath><g clip-path="url(#body{i})">"#
        ));
        if frame.belly_path() == Some(i) {
            if let Some(((bx, by), (rx, ry))) = a.belly {
                svg.ellipse(bx, by, rx, ry, &pal.belly.hex(), false);
            }
        }
        pattern::draw(svg, g.pattern, a, pal, i);
        shade(svg, a, pal, i);
        svg.raw("</g>");
        svg.line_c(d, STROKE, OUTLINE);
    }
}

/// Volume for body path `i`: a gentle light-to-dark wash from top to
/// bottom, the bottom quarter of the torso fading into a slightly deeper
/// shade of the body colour, and a large soft highlight on the upper left
/// of the head.
fn shade(svg: &mut Svg, a: &Anchors, pal: &Palette, i: usize) {
    if i == 0 {
        svg.raw(&format!(
            concat!(
                r##"<defs><linearGradient id="bodyWash" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffffff" stop-opacity="0.22"/><stop offset="0.5" stop-color="#ffffff" stop-opacity="0"/><stop offset="1" stop-color="{c}" stop-opacity="0.12"/></linearGradient>"##,
                r#"<linearGradient id="bodyLow" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{c}" stop-opacity="0"/><stop offset="1" stop-color="{c}" stop-opacity="0.5"/></linearGradient>"#,
                r##"<radialGradient id="bodyGloss"><stop offset="0" stop-color="#ffffff" stop-opacity="0.85"/><stop offset="0.55" stop-color="#ffffff" stop-opacity="0.4"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></radialGradient></defs>"##
            ),
            c = pal.body.deepen(0.12).hex()
        ));
    }
    let top = a.head_c.1 - a.head_r.1;
    let (x0, w) = (a.torso_c.0 - a.half_w * 1.3, a.half_w * 2.6);
    svg.raw(&format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" fill="url(#bodyWash)"/>"#,
        n(x0),
        n(top - 2.0),
        n(w),
        n(a.torso_bottom - top + 4.0)
    ));
    let h = (a.torso_bottom - a.torso_c.1).max(20.0) * 0.6;
    svg.raw(&format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" fill="url(#bodyLow)"/>"#,
        n(x0),
        n(a.torso_bottom - h),
        n(w),
        n(h + 2.0)
    ));
    if i + 1 == a.body_paths.len() {
        let (hx, hy) = a.head_c;
        let (rx, ry) = a.head_r;
        let (gx, gy) = (hx - rx * 0.48, hy - ry * 0.5);
        svg.raw(&format!(
            r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" transform="rotate(-35 {} {})" fill="url(#bodyGloss)"/>"#,
            n(gx),
            n(gy),
            n(rx * 0.36),
            n(ry * 0.22),
            n(gx),
            n(gy)
        ));
    }
}
