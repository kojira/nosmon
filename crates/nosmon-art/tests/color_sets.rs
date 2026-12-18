use nosmon_art::color_sets::{color_set_index, hue_of_set, COLOR_SETS};
use nosmon_art::genome::{ElderTrait, Lightness};
use nosmon_art::palette::{palette, Rgb};
use nosmon_art::{render_svg, Build, Element, Genome, Lineage, Stage, Types};

fn saturation(c: Rgb) -> f32 {
    let max = c.r.max(c.g).max(c.b);
    let min = c.r.min(c.g).min(c.b);
    let l = (max + min) / 2.0;
    if max == min {
        0.0
    } else {
        (max - min) / (1.0 - (2.0 * l - 1.0).abs())
    }
}

#[test]
fn every_hue_maps_to_a_set_and_every_set_is_reachable() {
    let mut seen = vec![false; COLOR_SETS.len()];
    for hue in 0..360u16 {
        seen[color_set_index(hue)] = true;
    }
    assert!(seen.iter().all(|&s| s));
    for i in 0..COLOR_SETS.len() {
        assert_eq!(color_set_index(hue_of_set(i)), i);
    }
}

/// Bodies stay clean colours: no grey or muddy sets, in any shade.
#[test]
fn bodies_are_never_grey() {
    for (i, set) in COLOR_SETS.iter().enumerate() {
        for lightness in Lightness::ALL {
            let g = Genome {
                hue: hue_of_set(i),
                lightness: *lightness,
                ..Genome::from_seed(3)
            };
            let p = palette(&g, Stage::Adult);
            let near_white = p.body.r.min(p.body.g).min(p.body.b) > 0.9;
            assert!(
                near_white || saturation(p.body) > 0.25,
                "{} {lightness:?} body {}",
                set.name,
                p.body.hex()
            );
        }
    }
}

/// Elements show through ornaments only; the body colour stays the same.
#[test]
fn element_does_not_tint_the_body() {
    let g = Genome::from_seed(5);
    let body = palette(&g, Stage::Larva).body.hex();
    let draw = |e| {
        render_svg(
            &g,
            Stage::Larva,
            Build::Clever,
            Lineage::Standard,
            Types::single(e),
            0,
            false,
        )
    };
    let (a, b) = (draw(Element::Normal), draw(Element::Grass));
    assert_ne!(a, b);
    assert!(a.contains(&body) && b.contains(&body));
}

#[test]
fn faded_elder_is_paler_but_keeps_its_colour() {
    let g = Genome {
        elder_trait: ElderTrait::Faded,
        lightness: Lightness::Mid,
        hue: hue_of_set(10),
        ..Genome::from_seed(8)
    };
    let adult = palette(&g, Stage::Adult).body;
    let elder = palette(&g, Stage::Elder).body;
    assert_ne!(adult.hex(), elder.hex());
    assert!(saturation(elder) > 0.3);
}
