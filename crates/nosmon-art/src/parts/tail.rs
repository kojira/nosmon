//! Tails (8), plus the "tail only" leg variant's big tail. Drawn behind the
//! body at the tail anchor.

use crate::genome::Tail;
use crate::palette::Palette;
use crate::parts::anchors::Anchors;
use crate::parts::shapes::bolt_d;
use crate::svg::{n, Svg};

pub fn draw(svg: &mut Svg, tail: Tail, a: &Anchors, pal: &Palette) {
    let body = pal.body.hex();
    let accent = pal.pattern.hex();
    svg.open_group(&format!("translate({} {})", n(a.tail.0), n(a.tail.1)));
    match tail {
        Tail::None => {}
        Tail::Short => svg.circle(6.0, 0.0, 12.0, &pal.belly.hex(), true),
        Tail::Curly => svg.line_c("M-4 4Q24 6 26 -12Q26 -26 14 -24Q6 -20 12 -12", 9.0, &body),
        Tail::Fluffy => {
            svg.path("M-6 8Q10 -34 34 -30Q46 -20 34 -6Q24 8 -6 12Z", &body);
            svg.fill("M26 -26Q40 -22 36 -10Q30 -16 26 -26Z", &pal.belly.hex());
        }
        Tail::Lightning => svg.path(&bolt_d(20.0, -14.0, 40.0), "#f6cf2a"),
        Tail::Fish => {
            svg.path(
                "M-8 4Q12 -2 20 -6L34 -20Q32 -2 36 14L20 6Q10 10 -8 12Z",
                &accent,
            );
        }
        Tail::Devil => {
            svg.line("M-4 4Q20 10 26 -14", 4.5);
            svg.path("M26 -26L34 -10L18 -12Z", &pal.accent.hex());
        }
        Tail::Stripe => {
            svg.path("M-6 2Q20 -4 34 -28Q42 -24 38 -16Q26 6 -6 14Z", &body);
            svg.line_c("M14 -2l8 8M24 -12l8 6", 5.0, &accent);
        }
    }
    svg.close_group();
}

/// Big mermaid-style tail used when legs are `TailOnly`.
pub fn draw_tail_only(svg: &mut Svg, a: &Anchors, pal: &Palette) {
    let (x, y) = (a.head_c.0, a.ground - 6.0);
    let d = format!(
        "M{} {}Q{} {} {} {}L{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z",
        n(x - 20.0),
        n(y - 10.0),
        n(x + 4.0),
        n(y + 14.0),
        n(x + 26.0),
        n(y + 10.0),
        n(x + 44.0),
        n(y - 2.0),
        n(x + 40.0),
        n(y + 18.0),
        n(x + 48.0),
        n(y + 28.0),
        n(x + 24.0),
        n(y + 24.0),
        n(x - 4.0),
        n(y + 26.0),
        n(x - 20.0),
        n(y - 10.0)
    );
    svg.path(&d, &pal.body.deepen(0.15).hex());
}
