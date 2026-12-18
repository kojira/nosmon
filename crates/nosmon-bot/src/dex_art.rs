//! Dex pictures: the page of one view and the card of one species.

use nosmon_art::png::PngError;
use nosmon_art::{portrait_svg, render_dex_card_png, render_dex_page_png, DexCell, Stage};
use nosmon_core::dex::{dex_species, DexSpecies};

use crate::art::{monster_svg, sample_svg};
use crate::dex_book::Reach;

/// Row of a species on the page: egg and larvae, adults, elders, venerable.
fn page_row(s: &DexSpecies) -> usize {
    let f = s.form();
    match f.stage {
        Stage::Egg | Stage::Larva => 0,
        Stage::Adult => 1,
        Stage::Elder if !f.venerable => 2,
        Stage::Elder => 3,
    }
}

fn page_rows() -> Vec<usize> {
    let mut rows = vec![0; 4];
    dex_species().iter().for_each(|s| rows[page_row(s)] += 1);
    rows.retain(|&r| r > 0);
    rows
}

/// One species on a page: its first find (if found) and the portrait of
/// the monster that found it (if any).
pub type DexPageCell<'a> = (&'a DexSpecies, Option<&'a Reach>, Option<&'a [u8]>);

/// The creature SVG of a species: the portrait of its representative, else
/// its look, else a sample creature of that form.
fn species_svg(s: &DexSpecies, reach: Option<&Reach>, portrait: Option<&[u8]>) -> String {
    if let Some(p) = portrait.filter(|_| reach.is_some()) {
        return portrait_svg(p);
    }
    match reach.and_then(|r| r.look.as_ref()) {
        Some(m) => monster_svg(m),
        None => sample_svg(s.form()),
    }
}

/// The page: every species in number order, found ones from `cells`.
pub fn dex_page_png(cells: &[DexPageCell]) -> Result<Vec<u8>, PngError> {
    let svgs: Vec<String> = cells
        .iter()
        .map(|(s, r, p)| species_svg(s, *r, *p))
        .collect();
    let dex_cells: Vec<DexCell> = cells
        .iter()
        .zip(&svgs)
        .map(|((s, r, _), svg)| DexCell {
            no: s.no,
            found: r.is_some(),
            creature: svg,
        })
        .collect();
    render_dex_page_png(&dex_cells, &page_rows())
}

/// One species, large; `found` is its first find, `portrait` that
/// monster's portrait at the species' stage.
pub fn dex_card_png(
    s: &DexSpecies,
    found: Option<&Reach>,
    portrait: Option<&[u8]>,
) -> Result<Vec<u8>, PngError> {
    let svg = species_svg(s, found, portrait);
    render_dex_card_png(DexCell {
        no: s.no,
        found: found.is_some(),
        creature: &svg,
    })
}
