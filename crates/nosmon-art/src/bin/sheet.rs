use nosmon_art::{render_svg, tile::tile_png, Build, Element, Genome, Stage, Types};

fn main() {
    let mut v = vec![];
    for (i, e) in Element::ALL.iter().enumerate() {
        for stage in [Stage::Egg, Stage::Larva, Stage::Adult] {
            let g = Genome::from_seed(i as u64 + 40);
            let t = Types { primary: *e, secondary: Some(Element::from_index(i + 3)) };
            v.push(render_svg(&g, stage, Build::Clever, t, 50));
        }
    }
    std::fs::write("/tmp/nm-sheet.png", tile_png(&v, 6, 170).unwrap()).unwrap();
}
