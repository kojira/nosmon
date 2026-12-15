//! Element ornaments: three per element. Which ones appear is decided by
//! [`crate::parts::ornament_plan`]; this module only draws them. Head
//! ornaments sit on the head anchors, body ornaments on the torso anchors.

use crate::model::{Element, Stage};
use crate::parts::anchors::{Anchors, Pt};
use crate::parts::ornament_plan::Plan;
use crate::parts::types_art as art;
use crate::svg::{n, Svg};

/// Ornaments are drawn either behind the body or in front of it (but always
/// before the face, so the face stays visible).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Back,
    Front,
}

/// Size of the secondary ornament relative to a primary one.
const SECONDARY_SCALE: f32 = 0.6;

/// Draws every planned ornament on `layer`.
pub fn draw(svg: &mut Svg, layer: Layer, plan: &Plan, stage: Stage, a: &Anchors) {
    let s = stage.ornament_scale();
    for p in &plan.placed {
        if p.secondary {
            // Mirror around the canvas centre so it lands opposite the primary.
            svg.open_group("translate(256 0) scale(-1 1)");
            one(svg, layer, p.element, p.k, a, s * SECONDARY_SCALE);
            svg.close_group();
        } else {
            one(svg, layer, p.element, p.k, a, s);
        }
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
    // Body ornaments keep `s`; head ornaments shrink with small heads.
    let hs = s * a.head_ornament_scale;
    let top = a.head_top();
    let side = a.head_point(48.0);
    let (tx, ty) = a.torso_c;
    let back = (tx + a.half_w * 0.8, ty + 6.0);
    let low = (tx - a.half_w * 0.55, a.torso_bottom - 12.0);
    let ground = (tx, a.ground);
    match (e, k) {
        (Element::Grass, 0) if want(Layer::Back) => at(svg, top, hs, art::sprout),
        (Element::Grass, 1) if want(Layer::Front) => at(svg, side, hs, art::flower),
        (Element::Grass, 2) if want(Layer::Front) => at(svg, low, s, art::vine),
        (Element::Thunder, 0) if want(Layer::Back) => at(svg, back, s, art::zig_tail),
        (Element::Thunder, 1) if want(Layer::Back) => at(svg, top, hs, art::bolt_horns),
        (Element::Thunder, 2) if want(Layer::Front) => at(svg, side, hs, art::static_sparks),
        (Element::Water, 0) if want(Layer::Back) => at(svg, top, hs, art::head_fin),
        (Element::Water, 1) if want(Layer::Front) => at(svg, side, hs, art::droplet),
        (Element::Water, 2) if want(Layer::Front) => at(svg, low, s, art::bubbles),
        (Element::Fire, 0) if want(Layer::Back) => {
            at(svg, a.head_c, s, |svg| art::mane(svg, a.head_r))
        }
        (Element::Fire, 1) if want(Layer::Back) => at(svg, back, s, art::fire_tail),
        (Element::Fire, 2) if want(Layer::Back) => at(svg, top, hs, art::flame),
        (Element::Wind, 0) if want(Layer::Back) => at(svg, (tx, ty + 10.0), s, |svg| {
            art::swirl_wings(svg, a.half_w)
        }),
        (Element::Wind, 1) if want(Layer::Back) => at(svg, top, hs, art::tuft),
        (Element::Wind, 2) if want(Layer::Front) => at(svg, low, s, art::scarf),
        (Element::Earth, 0) if want(Layer::Back) => at(svg, back, s, art::rock_shell),
        (Element::Earth, 1) if want(Layer::Front) => at(svg, ground, s, art::sand),
        (Element::Earth, 2) if want(Layer::Front) => at(svg, top, hs, art::moss),
        (Element::Flying, 0) if want(Layer::Back) => {
            at(svg, (tx, ty + 6.0), s, |svg| art::wings(svg, a.half_w))
        }
        (Element::Flying, 1) if want(Layer::Back) => at(svg, a.head_point(-30.0), hs, art::feather),
        (Element::Flying, 2) if want(Layer::Back) => {
            at(svg, (tx - a.half_w, a.ground - 4.0), s, art::cloud)
        }
        (Element::Robo, 0) if want(Layer::Back) => at(svg, top, hs, art::antenna),
        (Element::Robo, 1) if want(Layer::Front) => at(svg, low, s, art::bolt_nut),
        (Element::Robo, 2) if want(Layer::Front) => at(svg, side, hs, art::monitor),
        (Element::Ice, 0) if want(Layer::Back) => at(svg, top, hs, art::icicle_crown),
        (Element::Ice, 1) if want(Layer::Front) => at(svg, side, hs, art::snowflake),
        (Element::Ice, 2) if want(Layer::Front) => at(svg, low, s, art::frost),
        (Element::Light, 0) if want(Layer::Back) => at(svg, top, hs, art::halo),
        (Element::Light, 1) if want(Layer::Front) => at(svg, side, hs, art::sparkles),
        (Element::Light, 2) if want(Layer::Back) => {
            at(svg, a.head_c, s, |svg| art::aura(svg, a.head_r))
        }
        (Element::Dark, 0) if want(Layer::Back) => at(svg, top, hs, art::dark_horns),
        (Element::Dark, 1) if want(Layer::Back) => at(svg, ground, s, art::shadow),
        (Element::Dark, 2) if want(Layer::Front) => at(svg, side, hs, art::moon),
        (Element::Normal, 0) if want(Layer::Front) => at(svg, side, hs, art::ribbon),
        (Element::Normal, 1) if want(Layer::Back) => at(svg, top, hs, art::ahoge),
        (Element::Normal, 2) if want(Layer::Front) => at(svg, low, s, art::bandage),
        _ => {}
    }
}
