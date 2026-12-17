//! The dex page and card render at 768px for any number of found species.

use nosmon_art::{
    render_dex_card_png, render_dex_page_png, render_svg, Build, DexCell, Element, Genome, Lineage,
    Stage, Types, DEX_PAGE,
};

fn size(png: &[u8]) -> (u32, u32) {
    let w = u32::from_be_bytes(png[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(png[20..24].try_into().unwrap());
    (w, h)
}

#[test]
fn dex_pages_render_for_none_some_and_all_found() {
    let svg = render_svg(
        &Genome::from_seed(1),
        Stage::Adult,
        Build::Clever,
        Lineage::Standard,
        Types::single(Element::Fire),
        0,
        false,
    );
    let mut pngs = Vec::new();
    for found in [0, 1, 10, 18] {
        let cells: Vec<DexCell> = (0..18)
            .map(|i| DexCell {
                no: i + 1,
                found: i < found,
                creature: &svg,
            })
            .collect();
        let png = render_dex_page_png(&cells, &[3, 5, 5, 5]).unwrap();
        assert_eq!(size(&png), (DEX_PAGE, DEX_PAGE));
        pngs.push(png);
    }
    pngs.dedup();
    assert_eq!(pngs.len(), 4, "the fill shows on the page");
    for found in [false, true] {
        let png = render_dex_card_png(DexCell {
            no: 8,
            found,
            creature: &svg,
        })
        .unwrap();
        assert_eq!(size(&png), (DEX_PAGE, DEX_PAGE));
    }
}
