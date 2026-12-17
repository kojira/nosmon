//! Foods and plays drawn in action pictures.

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

/// Status bars on the status card, each rounded to a step of 20
/// (0, 20, …, 100) so only a few cards exist per look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusBars {
    /// おなか, きげん, せいけつ, トイレ, なかよし.
    Hatched([u8; 5]),
    /// An egg shows only its warmth.
    Egg(u8),
}

/// `v` (0..=100) rounded to the nearest 20.
pub fn bar_step(v: f32) -> u8 {
    ((v.clamp(0.0, 100.0) / 20.0).round() as u8) * 20
}

impl StatusBars {
    /// "80-60-100-20-40" or "egg-60".
    pub fn key(self) -> String {
        match self {
            StatusBars::Hatched(v) => v.map(|x| x.to_string()).join("-"),
            StatusBars::Egg(w) => format!("egg-{w}"),
        }
    }

    /// Inverse of [`StatusBars::key`]; only steps of 20 up to 100.
    pub fn from_key(key: &str) -> Option<StatusBars> {
        let step = |s: &str| s.parse::<u8>().ok().filter(|v| v % 20 == 0 && *v <= 100);
        if let Some(w) = key.strip_prefix("egg-") {
            return step(w).map(StatusBars::Egg);
        }
        let v: Vec<u8> = key.split('-').map(step).collect::<Option<_>>()?;
        Some(StatusBars::Hatched(v.try_into().ok()?))
    }
}
