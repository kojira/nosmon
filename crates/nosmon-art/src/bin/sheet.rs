use nosmon_art::{render_png, render_svg, Build, Element, Genome, Stage, Types};

fn main() {
    let g = Genome::from_seed(1);
    for (stage, file) in [(Stage::Egg, "/tmp/nosmon-egg.png"), (Stage::Larva, "/tmp/nosmon-larva.png")] {
        let svg = render_svg(&g, stage, Build::Sturdy, Types::single(Element::Grass), 60);
        std::fs::write(file, render_png(&svg, 512).unwrap()).unwrap();
    }
}
