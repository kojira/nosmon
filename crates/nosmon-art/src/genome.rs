//! The genome: fixed at hatching, deterministic from a seed.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::model::Build;
use crate::variants::variants;

variants! { Eyes { Wide, Normal, Narrow, Closed, Sharp, Droopy, Round, Sparkle, Jito, Half, Heart, Star, Swirl, Cyclops } }
variants! { Brows { None, Normal, Thick, Thin, Bushy, Sad, Angry, Maro, Worried, Unibrow } }
variants! { Mouth { Normal, PinkLips, ThickLips, Smile, Omega, Frown, Fang, Bucktooth, Pursed, Tongue, Open, Jagged, Beak, Whiskers } }
variants! { Ears { None, Rabbit, LopRabbit, Cat, Fox, Bear, Dog, FloppyDog, Mouse, Horns, Antennae, Fins } }
variants! { Cheeks { None, Blush, Spiral, Freckles, Stripes } }
variants! { Pattern { None, Patches, Stripes, Dots, Hearts, Stars, Bolts, Scales, Swirls, Gingham } }
variants! { Lightness { Pale, Mid, Deep } }
variants! { ShellShape { Oval, Round, Tall } }
variants! { ShellPattern { Plain, Dots, Zigzag, Stripes, Hearts, Stars, Waves, Patches } }
variants! { LarvaShape { Round, Wide, Tall, Drop, Mochi, Bean } }
variants! { BodyShape { Round, Drop, Chubby, Slim, Square, Pear, Snowman, Gourd } }
variants! { Arms { None, Nub, Long, Wings, Flippers, Claws, RoboArm } }
variants! { Legs { None, Stubby, Long, TailOnly, FourLegs, Flippers, Treads } }
variants! { Tail { None, Short, Curly, Fluffy, Lightning, Fish, Devil, Stripe } }
variants! { ElderTrait { Beard, BushyBrows, Cane, Faded } }
variants! { NeckLength { Short, Mid, Long } }
variants! { Plumage { Sparse, Fluffy, Lush } }
variants! { LegThickness { Thin, Mid, Thick } }

/// All inherited traits. Build-dependent choices (body/arms/legs) are resolved
/// by [`Genome::adult_frame`] so the genes stay fixed while the build shifts
/// the odds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Genome {
    pub seed: u64,
    pub eyes: Eyes,
    pub brows: Brows,
    pub mouth: Mouth,
    pub ears: Ears,
    pub cheeks: Cheeks,
    pub pattern: Pattern,
    /// Base hue in degrees, 0..=359.
    pub hue: u16,
    pub lightness: Lightness,
    /// Offset from the exact complement for the pattern colour, -30..=30.
    pub pattern_hue_shift: i16,
    pub shell_shape: ShellShape,
    pub shell_pattern: ShellPattern,
    pub larva_shape: LarvaShape,
    pub body: BodyShape,
    pub arms: Arms,
    pub legs: Legs,
    pub tail: Tail,
    pub elder_trait: ElderTrait,
    /// Ostrich lineage only: neck length, feather volume, leg thickness.
    pub neck: NeckLength,
    pub plumage: Plumage,
    pub leg_thickness: LegThickness,
}

fn pick<T: Copy>(rng: &mut ChaCha8Rng, all: &[T]) -> T {
    all[rng.random_range(0..all.len())]
}

impl Genome {
    pub fn from_seed(seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        Genome {
            seed,
            eyes: pick(&mut rng, Eyes::ALL),
            brows: pick(&mut rng, Brows::ALL),
            mouth: pick(&mut rng, Mouth::ALL),
            ears: pick(&mut rng, Ears::ALL),
            cheeks: pick(&mut rng, Cheeks::ALL),
            pattern: pick(&mut rng, Pattern::ALL),
            hue: rng.random_range(0..360),
            lightness: pick(&mut rng, Lightness::ALL),
            pattern_hue_shift: rng.random_range(-30..=30),
            shell_shape: pick(&mut rng, ShellShape::ALL),
            shell_pattern: pick(&mut rng, ShellPattern::ALL),
            larva_shape: pick(&mut rng, LarvaShape::ALL),
            body: pick(&mut rng, BodyShape::ALL),
            arms: pick(&mut rng, Arms::ALL),
            legs: pick(&mut rng, Legs::ALL),
            tail: pick(&mut rng, Tail::ALL),
            elder_trait: pick(&mut rng, ElderTrait::ALL),
            // Drawn last so genes rolled before the ostrich line stay stable.
            neck: pick(&mut rng, NeckLength::ALL),
            plumage: pick(&mut rng, Plumage::ALL),
            leg_thickness: pick(&mut rng, LegThickness::ALL),
        }
    }

    /// Hue bucket used for "same base colour" comparisons (30° buckets).
    pub fn hue_bucket(&self) -> u16 {
        self.hue / 30
    }

    /// True when ears, eyes, mouth and base colour all match `other`.
    pub fn looks_like(&self, other: &Genome) -> bool {
        self.ears == other.ears
            && self.eyes == other.eyes
            && self.mouth == other.mouth
            && self.hue_bucket() == other.hue_bucket()
            && self.lightness == other.lightness
    }

    /// Rolls a genome from `seed`, re-rolling (seed + 1, + 2, ...) until it
    /// does not look like any genome already in the room.
    pub fn from_seed_distinct(seed: u64, room: &[Genome]) -> Self {
        let mut s = seed;
        loop {
            let g = Genome::from_seed(s);
            if !room.iter().any(|o| g.looks_like(o)) {
                return g;
            }
            s = s.wrapping_add(1);
        }
    }

    /// Resolves body, arms and legs for an adult/elder. The inherited gene is
    /// favoured; the build adds weight to fitting parts.
    pub fn adult_frame(&self, build: Build) -> AdultFrame {
        let mut rng =
            ChaCha8Rng::seed_from_u64(self.seed ^ 0x6275_696c_6400 ^ build.index() as u64);
        AdultFrame {
            body: weighted(&mut rng, BodyShape::ALL, self.body, body_bias(build)),
            arms: weighted(&mut rng, Arms::ALL, self.arms, arms_bias(build)),
            legs: weighted(&mut rng, Legs::ALL, self.legs, legs_bias(build)),
        }
    }
}

/// Body parts after applying the build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AdultFrame {
    pub body: BodyShape,
    pub arms: Arms,
    pub legs: Legs,
}

/// Weight given to the inherited gene, versus 1 for every other variant plus
/// build bias.
const GENE_WEIGHT: u32 = 6;
const BIAS_WEIGHT: u32 = 3;

fn weighted<T: Copy + PartialEq>(rng: &mut ChaCha8Rng, all: &[T], gene: T, bias: &[T]) -> T {
    let w = |v: T| {
        1 + if v == gene { GENE_WEIGHT } else { 0 }
            + if bias.contains(&v) { BIAS_WEIGHT } else { 0 }
    };
    let total: u32 = all.iter().map(|&v| w(v)).sum();
    let mut roll = rng.random_range(0..total);
    for &v in all {
        let wv = w(v);
        if roll < wv {
            return v;
        }
        roll -= wv;
    }
    gene
}

fn body_bias(b: Build) -> &'static [BodyShape] {
    match b {
        Build::Sturdy => &[BodyShape::Chubby, BodyShape::Square, BodyShape::Snowman],
        Build::Nimble => &[BodyShape::Slim, BodyShape::Drop, BodyShape::Gourd],
        Build::Clever => &[BodyShape::Round, BodyShape::Gourd, BodyShape::Snowman],
        Build::Sulky => &[BodyShape::Pear, BodyShape::Drop, BodyShape::Round],
    }
}

fn arms_bias(b: Build) -> &'static [Arms] {
    match b {
        Build::Sturdy => &[Arms::Claws, Arms::RoboArm, Arms::Long],
        Build::Nimble => &[Arms::Wings, Arms::Long, Arms::Flippers],
        Build::Clever => &[Arms::Nub, Arms::RoboArm],
        Build::Sulky => &[Arms::None, Arms::Nub],
    }
}

fn legs_bias(b: Build) -> &'static [Legs] {
    match b {
        Build::Sturdy => &[Legs::FourLegs, Legs::Treads, Legs::Stubby],
        Build::Nimble => &[Legs::Long, Legs::TailOnly, Legs::Flippers],
        Build::Clever => &[Legs::Stubby, Legs::None],
        Build::Sulky => &[Legs::None, Legs::Stubby],
    }
}
