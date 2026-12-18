//! Pictures of a creature answering a command: eating, playing, bathing,
//! warming (egg), the toilet, resting, going out, being puzzled and the
//! status card.
//! The creature SVG from [`crate::render_svg`] is shrunk into the canvas and
//! props are drawn behind and in front of it.

pub use crate::action_kinds::{bar_step, Food, PlayKind, StatusBars};
use crate::parts::{bath_props, care_props, food_props, play_props, status_card};
use crate::render::{BodyFit, VIEW};
use crate::svg::{n, Svg};

/// What the creature is doing in the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    /// Eating one food group.
    Feed(Food),
    Snack,
    Play(PlayKind),
    /// Sitting in a bathtub with foam in front.
    Bath,
    /// An egg under a blanket with a hot-water bottle and hearts.
    Warm,
    /// Next to a potty, refreshed, with sparkles.
    Toilet,
    /// Napping on a cushion with a sleep mask and "zzz" (any refused care).
    Rest,
    /// Wearing a backpack by a house door (pickup and send home).
    Outing,
    /// Waving with question marks (help and unknown words).
    Help,
    /// A card: the creature, a plain name plate and the status bars.
    Status(StatusBars),
}

impl Action {
    /// Actions without a parameter, with their keys.
    const PLAIN: [(&'static str, Action); 7] = [
        ("snack", Action::Snack),
        ("bath", Action::Bath),
        ("warm", Action::Warm),
        ("toilet", Action::Toilet),
        ("rest", Action::Rest),
        ("outing", Action::Outing),
        ("help", Action::Help),
    ];

    /// "feed:fish", "snack", "play:mud", "bath", "status:80-60-100-20-40".
    pub fn key(self) -> String {
        match self {
            Action::Feed(f) => format!("feed:{}", f.key()),
            Action::Play(p) => format!("play:{}", p.key()),
            Action::Status(b) => format!("status:{}", b.key()),
            plain => Self::PLAIN
                .iter()
                .find(|(_, a)| *a == plain)
                .map(|(k, _)| (*k).to_owned())
                .expect("every plain action has a key"),
        }
    }

    /// Inverse of [`Action::key`]; `None` for an unknown key.
    pub fn from_key(key: &str) -> Option<Action> {
        if let Some((_, a)) = Self::PLAIN.iter().find(|(k, _)| *k == key) {
            return Some(*a);
        }
        if let Some(b) = key.strip_prefix("status:") {
            return StatusBars::from_key(b).map(Action::Status);
        }
        if let Some(f) = key.strip_prefix("feed:") {
            return Food::ALL
                .into_iter()
                .find(|x| x.key() == f)
                .map(Action::Feed);
        }
        let p = key.strip_prefix("play:")?;
        PlayKind::ALL
            .into_iter()
            .find(|x| x.key() == p)
            .map(Action::Play)
    }
}

/// Where the shrunk creature goes: (x, y, scale).
fn placement(action: Action, fit: BodyFit) -> (f32, f32, f32) {
    match action {
        Action::Bath => bath_props::placement(fit),
        Action::Warm | Action::Toilet | Action::Rest | Action::Outing | Action::Help => {
            care_props::placement(action, fit)
        }
        Action::Status(_) => status_card::placement(fit),
        Action::Play(PlayKind::Chase) => (72.0, 58.0, 0.72),
        Action::Play(PlayKind::Kite) => (0.0, 74.0, 0.68),
        Action::Play(PlayKind::Hide) => (36.0, 58.0, 0.72),
        Action::Play(PlayKind::Mud | PlayKind::Water) => (36.0, 52.0, 0.72),
        _ => (0.0, 58.0, 0.72),
    }
}

/// The inner markup of a full creature SVG (without the outer `<svg>`).
fn inner(creature_svg: &str) -> &str {
    let start = creature_svg.find('>').map_or(0, |i| i + 1);
    let end = creature_svg.rfind("</svg>").unwrap_or(creature_svg.len());
    &creature_svg[start..end.max(start)]
}

/// What the props may touch: the drawn creature's face, or only what is
/// around the body (a portrait, whose face position is unknown).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Props {
    OnFace,
    OffFace,
}

/// The creature (an SVG from [`crate::render_svg`]) doing `action`. `fit`
/// is [`crate::render::body_fit`] for the same creature.
pub fn render_action_svg(creature_svg: &str, fit: BodyFit, action: Action) -> String {
    compose(creature_svg, fit, action, Props::OnFace)
}

/// [`render_action_svg`] with `props` deciding whether props may cover
/// the face.
pub(crate) fn compose(creature_svg: &str, fit: BodyFit, action: Action, props: Props) -> String {
    let mut svg = Svg::default();
    svg.raw(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {v} {v}" width="{v}" height="{v}">"#,
        v = n(VIEW)
    ));
    let (x, y, s) = placement(action, fit);
    let at = care_props::Place { x, y, s, fit };
    match action {
        Action::Play(p) => play_props::back(&mut svg, p),
        Action::Bath => bath_props::back(&mut svg),
        Action::Status(b) => status_card::back(&mut svg, b),
        Action::Feed(_) | Action::Snack => {}
        _ => care_props::back(&mut svg, action, at),
    }
    if action == Action::Bath {
        bath_props::open_clip(&mut svg);
    }
    svg.open_group(&format!("translate({} {}) scale({})", n(x), n(y), s));
    svg.raw(inner(creature_svg));
    svg.close_group();
    if action == Action::Bath {
        svg.close_group();
    }
    match action {
        Action::Feed(f) => food_props::bowl(&mut svg, f),
        Action::Snack => food_props::snack(&mut svg),
        Action::Play(p) => play_props::front(&mut svg, p),
        Action::Bath => bath_props::front(&mut svg),
        Action::Status(b) => status_card::front(&mut svg, b),
        Action::Rest if props == Props::OffFace => crate::portrait::rest_front(&mut svg, at),
        _ => care_props::front(&mut svg, action, at),
    }
    svg.raw("</svg>");
    svg.buf
}
