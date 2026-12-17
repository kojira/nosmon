//! Pictures of a creature doing something: eating a food, playing or
//! taking a bath.
//! The creature SVG from [`crate::render_svg`] is shrunk into the canvas and
//! props are drawn behind and in front of it.

use crate::parts::{bath_props, food_props, play_props};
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
}

/// Food groups drawn on the bowl (the game's foods.toml groups plus plain
/// rice and an unknown food).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Food {
    Plain,
    Vegetable,
    Fish,
    Spicy,
    Battery,
    Stone,
    Bug,
    Ice,
    Honey,
    Mushroom,
    Fluffy,
    /// Rice balls and bread.
    Rice,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayKind {
    Chase,
    Ball,
    Mud,
    Water,
    Hide,
    Kite,
}

impl Food {
    pub const ALL: [Food; 13] = [
        Food::Plain,
        Food::Vegetable,
        Food::Fish,
        Food::Spicy,
        Food::Battery,
        Food::Stone,
        Food::Bug,
        Food::Ice,
        Food::Honey,
        Food::Mushroom,
        Food::Fluffy,
        Food::Rice,
        Food::Unknown,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Food::Plain => "plain",
            Food::Vegetable => "vegetable",
            Food::Fish => "fish",
            Food::Spicy => "spicy",
            Food::Battery => "battery",
            Food::Stone => "stone",
            Food::Bug => "bug",
            Food::Ice => "ice",
            Food::Honey => "honey",
            Food::Mushroom => "mushroom",
            Food::Fluffy => "fluffy",
            Food::Rice => "rice",
            Food::Unknown => "unknown",
        }
    }
}

impl PlayKind {
    pub const ALL: [PlayKind; 6] = [
        PlayKind::Chase,
        PlayKind::Ball,
        PlayKind::Mud,
        PlayKind::Water,
        PlayKind::Hide,
        PlayKind::Kite,
    ];

    pub fn key(self) -> &'static str {
        match self {
            PlayKind::Chase => "chase",
            PlayKind::Ball => "ball",
            PlayKind::Mud => "mud",
            PlayKind::Water => "water",
            PlayKind::Hide => "hide",
            PlayKind::Kite => "kite",
        }
    }
}

impl Action {
    /// "feed:fish", "snack", "play:mud", "bath".
    pub fn key(self) -> String {
        match self {
            Action::Feed(f) => format!("feed:{}", f.key()),
            Action::Snack => "snack".to_owned(),
            Action::Play(p) => format!("play:{}", p.key()),
            Action::Bath => "bath".to_owned(),
        }
    }

    /// Inverse of [`Action::key`]; `None` for an unknown key.
    pub fn from_key(key: &str) -> Option<Action> {
        match key {
            "snack" => return Some(Action::Snack),
            "bath" => return Some(Action::Bath),
            _ => {}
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

/// The creature (an SVG from [`crate::render_svg`]) doing `action`. `fit`
/// is [`crate::render::body_fit`] for the same creature.
pub fn render_action_svg(creature_svg: &str, fit: BodyFit, action: Action) -> String {
    let mut svg = Svg::default();
    svg.raw(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {v} {v}" width="{v}" height="{v}">"#,
        v = n(VIEW)
    ));
    match action {
        Action::Play(p) => play_props::back(&mut svg, p),
        Action::Bath => bath_props::back(&mut svg),
        Action::Feed(_) | Action::Snack => {}
    }
    let (x, y, s) = placement(action, fit);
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
    }
    svg.raw("</svg>");
    svg.buf
}
