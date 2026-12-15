use nosmon_art::{render_svg, tile::tile_png, Build, Element, Genome, Stage, Types};

fn main() {
    let mut v = vec![];
    for seed in 0..24u64 {
        let g = Genome::from_seed(seed);
        let stage = if seed < 8 { Stage::Larva } else { Stage::Adult };
        v.push(render_svg(&g, stage, Build::from_index(seed as usize), Types::single(Element::Normal), 60));
    }
    std::fs::write("/tmp/nm-sheet.png", tile_png(&v, 6, 200).unwrap()).unwrap();
}
