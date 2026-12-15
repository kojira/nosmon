fn main() {
    let svg = nosmon_art::doctor::doctor_svg();
    let png = nosmon_art::png::render_png(&svg, 512).unwrap();
    std::fs::write(std::env::args().nth(1).unwrap(), png).unwrap();
}
