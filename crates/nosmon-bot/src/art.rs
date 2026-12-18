//! Renders a monster's current look to a 512px PNG with nosmon-art.

use anyhow::Result;
use nosmon_art::{
    body_fit, render_action_svg, render_png, render_portrait_action_svg, render_svg, Action, Build,
};
use nosmon_core::monster::Monster;

pub const PICTURE_SIZE: u32 = 512;

/// The art inputs that change the picture. Equal keys give equal PNGs.
pub fn look_key(m: &Monster) -> String {
    let t = m.types.types();
    format!(
        "{}:{}:{:?}:{:?}:{:?}:{:?}:{}:{}",
        m.genome.seed,
        m.stage.name(),
        m.build,
        m.lineage,
        t.primary,
        t.secondary,
        warmth_bucket(m),
        m.neck_hint
    )
}

/// [`look_key`] plus the portrait shown instead of the drawing, so a new
/// portrait makes new pictures.
pub fn shown_look_key(m: &Monster, portrait_sha: Option<&str>) -> String {
    match portrait_sha {
        Some(sha) => format!("{}|portrait:{sha}", look_key(m)),
        None => look_key(m),
    }
}

/// Egg cracks follow warmth; quantised so tiny changes do not re-upload.
fn warmth_bucket(m: &Monster) -> u8 {
    (m.status.warmth.round() as u8 / 25) * 25
}

pub fn render_monster_png(m: &Monster) -> Result<Vec<u8>> {
    Ok(render_png(&monster_svg(m), PICTURE_SIZE)?)
}

/// The current look doing `action` (eating, playing, bathing), 512px.
pub fn render_action_png(m: &Monster, action: Action) -> Result<Vec<u8>> {
    let build = m.build.unwrap_or(Build::Sturdy);
    let fit = body_fit(&m.genome, m.stage, build, m.lineage, m.neck_hint);
    let svg = render_action_svg(&monster_svg(m), fit, action);
    Ok(render_png(&svg, PICTURE_SIZE)?)
}

/// Like [`render_action_png`], showing `portrait` (a portrait PNG) instead
/// of the drawing when there is one.
pub fn render_shown_action_png(
    m: &Monster,
    portrait: Option<&[u8]>,
    action: Action,
) -> Result<Vec<u8>> {
    match portrait.and_then(|p| render_portrait_action_svg(p, action)) {
        Some(svg) => Ok(render_png(&svg, PICTURE_SIZE)?),
        None => render_action_png(m, action),
    }
}

/// The creature SVG of the current look.
pub fn monster_svg(m: &Monster) -> String {
    render_svg(
        &m.genome,
        m.stage,
        m.build.unwrap_or(Build::Sturdy),
        m.lineage,
        m.types.types(),
        warmth_bucket(m),
        m.neck_hint,
    )
}

/// A plain creature of a dex species' form (for silhouettes and finds
/// whose look is unknown): a fixed genome, normal type.
pub fn sample_svg(form: nosmon_core::dex::SpeciesForm) -> String {
    let genome = nosmon_art::Genome::from_seed(SAMPLE_SEED);
    let stage = form.stage;
    render_svg(
        &genome,
        stage,
        form.build.unwrap_or(Build::Sturdy),
        form.lineage,
        nosmon_art::Types::single(nosmon_art::Element::Normal),
        0,
        false,
    )
}

/// Genome of the sample creature.
const SAMPLE_SEED: u64 = 3;
