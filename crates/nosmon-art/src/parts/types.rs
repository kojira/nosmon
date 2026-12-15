//! Element ornaments: three per element. The primary element shows more of
//! them as the stage advances (egg 1, larva 2, adult/elder 3); the secondary
//! element shows one small ornament mirrored to the other side.

use crate::model::{Element, Stage, Types};
use crate::parts::anchors::{Anchors, Pt};
use crate::parts::types_art as art;
use crate::svg::{n, Svg};

/// Ornaments are drawn either behind the body or in front of it (but always
/// before the face, so the face stays visible).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Back,
    Front,
}

/// Number of ornaments of the primary element shown at each stage.
pub fn primary_count(stage: Stage) -> usize {
    match stage {
        Stage::Egg => 1,
        Stage::Larva => 2,
        Stage::Adult | Stage::Elder => 3,
    }
}

/// Size of the secondary ornament relative to a primary one.
const SECONDARY_SCALE: f32 = 0.6;

/// Draws every ornament on `layer`. `pick` rotates which of the three
/// ornaments appear first (from the genome) so early stages vary.
pub fn draw(svg: &mut Svg, layer: Layer, types: Types, stage: Stage, a: &Anchors, pick: usize) {
    let s = stage.ornament_scale();
    for k in 0..primary_count(stage) {
        one(svg, layer, types.primary, (pick + k) % 3, a, s);
    }
    if let Some(sec) = types.secondary.filter(|&e| e != types.primary) {
        // Mirror around the canvas centre so it lands opposite the primary.
        svg.open_group("translate(256 0) scale(-1 1)");
        one(svg, layer, sec, pick % 3, a, s * SECONDARY_SCALE);
        svg.close_group();
    }
}

/// Runs `f` inside a group translated to `p` and scaled by `s`.
pub fn at(svg: &mut Svg, p: Pt, s: f32, f: impl FnOnce(&mut Svg)) {
    svg.open_group(&format!("translate({} {}) scale({})", n(p.0), n(p.1), n(s)));
    f(svg);
    svg.close_group();
}

fn one(svg: &mut Svg, layer: Layer, e: Element, k: usize, a: &Anchors, s: f32) {
    let want = |l: Layer| l == layer;
    let top = a.head_top();
    let side = a.head_point(48.0);
    let back = (a.head_c.0 + a.half_w * 0.8, a.head_c.1 + 6.0);
    let low = (a.head_c.0 - a.half_w * 0.55, a.ground - 12.0);
    let ground = (a.head_c.0, a.ground);
    match (e, k) {
        (Element::Grass, 0) if want(Layer::Back) => at(svg, top, s, art::sprout),
        (Element::Grass, 1) if want(Layer::Front) => at(svg, side, s, art::flower),
        (Element::Grass, 2) if want(Layer::Front) => at(svg, low, s, art::vine),
        (Element::Thunder, 0) if want(Layer::Back) => at(svg, back, s, art::zig_tail),
        (Element::Thunder, 1) if want(Layer::Back) => at(svg, top, s, art::bolt_horns),
        (Element::Thunder, 2) if want(Layer::Front) => at(svg, side, s, art::static_sparks),
        (Element::Water, 0) if want(Layer::Back) => at(svg, top, s, art::head_fin),
        (Element::Water, 1) if want(Layer::Front) => at(svg, side, s, art::droplet),
        (Element::Water, 2) if want(Layer::Front) => at(svg, low, s, art::bubbles),
        (Element::Fire, 0) if want(Layer::Back) => {
            at(svg, a.head_c, s, |svg| art::mane(svg, a.head_r))
        }
        (Element::Fire, 1) if want(Layer::Back) => at(svg, back, s, art::fire_tail),
        (Element::Fire, 2) if want(Layer::Back) => at(svg, top, s, art::flame),
        (Element::Wind, 0) if want(Layer::Back) => {
            at(svg, (a.head_c.0, a.head_c.1 + 10.0), s, |svg| {
                art::swirl_wings(svg, a.half_w)
            })
        }
        (Element::Wind, 1) if want(Layer::Back) => at(svg, top, s, art::tuft),
        (Element::Wind, 2) if want(Layer::Front) => at(svg, low, s, art::scarf),
        (Element::Earth, 0) if want(Layer::Back) => at(svg, back, s, art::rock_shell),
        (Element::Earth, 1) if want(Layer::Front) => at(svg, ground, s, art::sand),
        (Element::Earth, 2) if want(Layer::Front) => at(svg, top, s, art::moss),
        (Element::Flying, 0) if want(Layer::Back) => {
            at(svg, (a.head_c.0, a.head_c.1 + 6.0), s, |svg| {
                art::wings(svg, a.half_w)
            })
        }
        (Element::Flying, 1) if want(Layer::Back) => at(svg, a.head_point(-30.0), s, art::feather),
        (Element::Flying, 2) if want(Layer::Back) => {
            at(svg, (a.head_c.0 - a.half_w, a.ground - 4.0), s, art::cloud)
        }
        (Element::Robo, 0) if want(Layer::Back) => at(svg, top, s, art::antenna),
        (Element::Robo, 1) if want(Layer::Front) => at(svg, low, s, art::bolt_nut),
        (Element::Robo, 2) if want(Layer::Front) => at(svg, side, s, art::monitor),
        (Element::Ice, 0) if want(Layer::Back) => at(svg, top, s, art::icicle_crown),
        (Element::Ice, 1) if want(Layer::Front) => at(svg, side, s, art::snowflake),
        (Element::Ice, 2) if want(Layer::Front) => at(svg, low, s, art::frost),
        (Element::Light, 0) if want(Layer::Back) => at(svg, top, s, art::halo),
        (Element::Light, 1) if want(Layer::Front) => at(svg, side, s, art::sparkles),
        (Element::Light, 2) if want(Layer::Back) => {
            at(svg, a.head_c, s, |svg| art::aura(svg, a.head_r))
        }
        (Element::Dark, 0) if want(Layer::Back) => at(svg, top, s, art::dark_horns),
        (Element::Dark, 1) if want(Layer::Back) => at(svg, ground, s, art::shadow),
        (Element::Dark, 2) if want(Layer::Front) => at(svg, side, s, art::moon),
        (Element::Normal, 0) if want(Layer::Front) => at(svg, side, s, art::ribbon),
        (Element::Normal, 1) if want(Layer::Back) => at(svg, top, s, art::ahoge),
        (Element::Normal, 2) if want(Layer::Front) => at(svg, low, s, art::bandage),
        _ => {}
    }
}
