//! Sheet layouts used by the `sheet` binary.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::color_sets::{hue_of_set, COLOR_SETS};
use crate::genome::{Brows, Ears, Eyes, Lightness, Mouth};
use crate::model::{Build, Element, Lineage, Stage, Types};
use crate::render::render_svg;
use crate::tile::tile_png;
use crate::Genome;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Random,
    Stages,
    Types,
    Parts,
    Actions,
    Commands,
    Colors,
}

impl Mode {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "random" => Some(Mode::Random),
            "stages" => Some(Mode::Stages),
            "types" => Some(Mode::Types),
            "parts" => Some(Mode::Parts),
            "actions" => Some(Mode::Actions),
            "commands" => Some(Mode::Commands),
            "colors" => Some(Mode::Colors),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SheetArgs {
    pub mode: Mode,
    pub seed: u64,
    pub stage: Option<Stage>,
    pub element: Option<Element>,
    pub build: Option<Build>,
    pub lineage: Lineage,
    pub count: usize,
    pub cols: Option<usize>,
    pub cell: u32,
    pub out: String,
}

impl SheetArgs {
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut a = SheetArgs {
            mode: Mode::Random,
            seed: 1,
            stage: None,
            element: None,
            build: None,
            lineage: Lineage::Standard,
            count: 100,
            cols: None,
            cell: 128,
            out: String::new(),
        };
        let mut it = args.iter();
        while let Some(flag) = it.next() {
            let mut val = || it.next().cloned().ok_or(format!("{flag} needs a value"));
            match flag.as_str() {
                "--mode" => {
                    let m = val()?;
                    a.mode = Mode::parse(&m).ok_or(format!("unknown mode {m}"))?;
                }
                "--lineage" => {
                    a.lineage = Lineage::parse(&val()?).ok_or("bad --lineage")?;
                }
                "--seed" => a.seed = val()?.parse().map_err(|_| "bad --seed")?,
                "--stage" => a.stage = Some(Stage::parse(&val()?).ok_or("bad --stage")?),
                "--type" => a.element = Some(Element::parse(&val()?).ok_or("bad --type")?),
                "--build" => a.build = Some(Build::parse(&val()?).ok_or("bad --build")?),
                "--count" => a.count = val()?.parse().map_err(|_| "bad --count")?,
                "--cols" => a.cols = Some(val()?.parse().map_err(|_| "bad --cols")?),
                "--cell" => a.cell = val()?.parse().map_err(|_| "bad --cell")?,
                "--out" => a.out = val()?,
                f => return Err(format!("unknown flag {f}")),
            }
        }
        if a.out.is_empty() {
            return Err("--out is required".into());
        }
        if !(16..=512).contains(&a.cell) || a.count == 0 || a.count > 2000 {
            return Err("--cell must be 16..=512 and --count 1..=2000".into());
        }
        Ok(a)
    }
}

/// Returns (svgs, columns) for the requested layout.
pub fn build(a: &SheetArgs) -> (Vec<String>, usize) {
    let mut rng = ChaCha8Rng::seed_from_u64(a.seed);
    let types = |rng: &mut ChaCha8Rng| {
        let primary = a
            .element
            .unwrap_or_else(|| Element::from_index(rng.random_range(0..Element::COUNT)));
        let secondary = rng
            .random_bool(0.4)
            .then(|| Element::from_index(rng.random_range(0..Element::COUNT)));
        Types { primary, secondary }
    };
    let build_of = |rng: &mut ChaCha8Rng| {
        a.build
            .unwrap_or_else(|| Build::from_index(rng.random_range(0..Build::COUNT)))
    };
    match a.mode {
        Mode::Random => {
            let v = (0..a.count)
                .map(|_| {
                    let g = Genome::from_seed(rng.random());
                    let stage = a
                        .stage
                        .unwrap_or_else(|| Stage::from_index(rng.random_range(0..Stage::COUNT)));
                    let (t, b) = (types(&mut rng), build_of(&mut rng));
                    render(&g, stage, b, a.lineage, t, rng.random_range(0..=100))
                })
                .collect();
            (v, a.cols.unwrap_or(10))
        }
        Mode::Stages => {
            let stages: Vec<Stage> = a
                .stage
                .map(|s| vec![s])
                .unwrap_or_else(|| Stage::ALL.to_vec());
            let mut v = vec![];
            for stage in stages {
                for _ in 0..20 {
                    let g = Genome::from_seed(rng.random());
                    let (t, b) = (types(&mut rng), build_of(&mut rng));
                    v.push(render(
                        &g,
                        stage,
                        b,
                        a.lineage,
                        t,
                        rng.random_range(0..=100),
                    ));
                }
            }
            (v, a.cols.unwrap_or(5))
        }
        Mode::Types => {
            let genomes: Vec<Genome> = (0..Element::COUNT)
                .map(|_| Genome::from_seed(rng.random()))
                .collect();
            let mut v = vec![];
            for stage in [Stage::Egg, Stage::Larva, Stage::Adult, Stage::Elder] {
                // The ostrich line has no egg row of its own.
                if stage == Stage::Egg && a.lineage == Lineage::Ostrich {
                    continue;
                }
                for (i, e) in Element::ALL.iter().enumerate() {
                    let b = build_of(&mut rng);
                    let t = Types::single(*e);
                    v.push(render(&genomes[i], stage, b, a.lineage, t, 75));
                }
            }
            (v, Element::COUNT)
        }
        Mode::Parts => (parts(a.seed), 14),
        Mode::Actions => crate::sheet_actions::build(a.seed),
        Mode::Commands => crate::sheet_actions::build_commands(a.seed),
        Mode::Colors => (colors(a), COLOR_SETS.len()),
    }
}

/// Renders with the larva hint shown whenever the lineage is not standard.
fn render(g: &Genome, stage: Stage, b: Build, l: Lineage, t: Types, warmth: u8) -> String {
    render_svg(g, stage, b, l, t, warmth, l != Lineage::Standard)
}

/// The same creature painted with every colour set: one column per set,
/// rows pale/mid/deep adult, then larva and egg.
fn colors(a: &SheetArgs) -> Vec<String> {
    let base = Genome::from_seed(a.seed);
    let t = Types::single(a.element.unwrap_or(Element::Normal));
    let b = a.build.unwrap_or(Build::Clever);
    let rows = [
        (Stage::Adult, Lightness::Pale),
        (Stage::Adult, Lightness::Mid),
        (Stage::Adult, Lightness::Deep),
        (Stage::Larva, base.lightness),
        (Stage::Egg, base.lightness),
    ];
    let mut v = vec![];
    for (stage, lightness) in rows {
        for i in 0..COLOR_SETS.len() {
            let hue = hue_of_set(i);
            let g = Genome {
                hue,
                lightness,
                ..base
            };
            v.push(render(&g, stage, b, a.lineage, t, 40));
        }
    }
    v
}

/// One row per part family; every other gene fixed to a plain base.
fn parts(seed: u64) -> Vec<String> {
    let mut base = Genome::from_seed(seed);
    base.eyes = Eyes::Normal;
    base.brows = Brows::None;
    base.mouth = Mouth::Normal;
    base.ears = Ears::None;
    base.pattern = crate::genome::Pattern::None;
    base.cheeks = crate::genome::Cheeks::Blush;
    base.larva_shape = crate::genome::LarvaShape::Round;
    let t = Types::single(Element::Normal);
    let r = |g: Genome| render(&g, Stage::Larva, Build::Clever, Lineage::Standard, t, 0);
    let mut v = vec![];
    let mut row = |cells: Vec<String>| {
        let pad = 14 - cells.len();
        v.extend(cells);
        v.extend(std::iter::repeat_n(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"/>"#.to_string(),
            pad,
        ));
    };
    row(Eyes::ALL
        .iter()
        .map(|&e| r(Genome { eyes: e, ..base }))
        .collect());
    row(Brows::ALL
        .iter()
        .map(|&b| r(Genome { brows: b, ..base }))
        .collect());
    row(Mouth::ALL
        .iter()
        .map(|&m| r(Genome { mouth: m, ..base }))
        .collect());
    row(Ears::ALL
        .iter()
        .map(|&e| r(Genome { ears: e, ..base }))
        .collect());
    v
}

pub fn write(a: &SheetArgs) -> Result<(), Box<dyn std::error::Error>> {
    let (svgs, cols) = build(a);
    let png = tile_png(&svgs, cols, a.cell)?;
    std::fs::write(&a.out, png)?;
    Ok(())
}
