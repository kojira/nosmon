use nosmon_art::genome::{Arms, BodyShape, Brows, Cheeks, Ears, Eyes, Legs, Mouth, Pattern, Tail};
use nosmon_art::{render_png, render_svg, Build, Element, Genome, Lineage, Stage, Types};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

#[test]
fn same_input_gives_same_svg() {
    for seed in [0u64, 1, 42, u64::MAX] {
        let t = Types {
            primary: Element::Fire,
            secondary: Some(Element::Ice),
        };
        for stage in Stage::ALL {
            for l in Lineage::ALL {
                for hint in [false, true] {
                    let g = Genome::from_seed(seed);
                    let a = render_svg(&g, *stage, Build::Nimble, *l, t, 55, hint);
                    let b = render_svg(&g, *stage, Build::Nimble, *l, t, 55, hint);
                    assert_eq!(a, b);
                }
            }
        }
    }
    assert_eq!(Genome::from_seed(7), Genome::from_seed(7));
    assert_ne!(Genome::from_seed(7), Genome::from_seed(8));
}

/// Every lineage × stage × primary element × 1000 random genomes renders to
/// PNG. Larvae alternate the ostrich hint on and off.
/// Rasterised at 128px to keep the test light; 512 is checked separately.
#[test]
fn random_genomes_render_for_all_stages_and_elements() {
    let mut rng = ChaCha8Rng::seed_from_u64(1145);
    for i in 0..1000u64 {
        let g = Genome::from_seed(rng.random());
        let build = Build::from_index(i as usize);
        let warmth = rng.random_range(0..=100);
        for l in Lineage::ALL {
            for stage in Stage::ALL {
                for e in Element::ALL {
                    let secondary = Some(Element::from_index(rng.random_range(0..Element::COUNT)));
                    let t = Types {
                        primary: *e,
                        secondary,
                    };
                    let hint = i % 2 == 0;
                    let svg = render_svg(&g, *stage, build, *l, t, warmth, hint);
                    let png = render_png(&svg, 128).expect("png");
                    assert!(png.starts_with(b"\x89PNG"));
                }
            }
        }
    }
}

#[test]
fn renders_both_output_sizes() {
    let svg = render_svg(
        &Genome::from_seed(3),
        Stage::Adult,
        Build::Sturdy,
        Lineage::Standard,
        Types::single(Element::Robo),
        0,
        false,
    );
    for size in nosmon_art::png::SIZES {
        let pix = nosmon_art::png::render_pixmap(&svg, size).unwrap();
        assert_eq!((pix.width(), pix.height()), (size, size));
        let png = render_png(&svg, size).unwrap();
        assert!(png.len() > 100);
    }
}

#[test]
fn part_counts_match_design() {
    assert_eq!(Eyes::COUNT, 14);
    assert_eq!(Brows::COUNT, 10);
    assert_eq!(Mouth::COUNT, 14);
    assert_eq!(Ears::COUNT, 12);
    assert_eq!(Cheeks::COUNT, 5);
    assert_eq!(Pattern::COUNT, 10);
    assert_eq!(BodyShape::COUNT, 8);
    assert_eq!(Arms::COUNT, 7);
    assert_eq!(Legs::COUNT, 7);
    assert_eq!(Tail::COUNT, 8);
    assert_eq!(Element::COUNT, 12);
    let adult: u64 = [14u64, 10, 14, 12, 5, 10, 8, 7, 7, 8].iter().product();
    // The design note estimated ~530M; the exact product is ~3.69 billion.
    assert_eq!(adult, 3_687_936_000);
}

/// Nothing is drawn outside the canvas: the alpha of the 1px border is zero
/// for a broad sample of genomes, in every lineage.
#[test]
fn creatures_stay_inside_canvas() {
    let mut rng = ChaCha8Rng::seed_from_u64(9);
    for i in 0..300 {
        let lineage = Lineage::from_index(i);
        let g = Genome::from_seed(rng.random());
        let t = Types {
            primary: Element::from_index(rng.random_range(0..12)),
            secondary: Some(Element::from_index(rng.random_range(0..12))),
        };
        for stage in Stage::ALL {
            let b = Build::from_index(rng.random_range(0..4));
            let svg = render_svg(&g, *stage, b, lineage, t, 100, i % 2 == 0);
            let pix = nosmon_art::png::render_pixmap(&svg, 64).unwrap();
            let w = pix.width();
            for (i, px) in pix.pixels().iter().enumerate() {
                let (x, y) = (i as u32 % w, i as u32 / w);
                if x == 0 || y == 0 || x == w - 1 || y == w - 1 {
                    assert_eq!(
                        px.alpha(),
                        0,
                        "seed {} {lineage:?} stage {stage:?} touches edge at {x},{y}",
                        g.seed
                    );
                }
            }
        }
    }
}

#[test]
fn distinct_reroll_avoids_lookalikes() {
    let mut room = vec![];
    for s in 0..40u64 {
        let g = Genome::from_seed_distinct(s * 1000, &room);
        assert!(room.iter().all(|o: &Genome| !g.looks_like(o)));
        room.push(g);
    }
}

#[test]
fn element_tint_changes_colour() {
    let g = Genome::from_seed(5);
    let a = render_svg(
        &g,
        Stage::Larva,
        Build::Clever,
        Lineage::Standard,
        Types::single(Element::Normal),
        0,
        false,
    );
    let b = render_svg(
        &g,
        Stage::Larva,
        Build::Clever,
        Lineage::Standard,
        Types::single(Element::Grass),
        0,
        false,
    );
    assert_ne!(a, b);
}

/// Every eye kind draws its own picture, and the open eyes carry the
/// gradient iris with white highlights.
#[test]
fn eye_kinds_are_distinct_and_open_eyes_shine() {
    let base = Genome::from_seed(9);
    let t = Types::single(Element::Water);
    let svgs: Vec<String> = Eyes::ALL
        .iter()
        .map(|&e| {
            let g = Genome { eyes: e, ..base };
            render_svg(
                &g,
                Stage::Larva,
                Build::Clever,
                Lineage::Standard,
                t,
                0,
                false,
            )
        })
        .collect();
    for (i, a) in svgs.iter().enumerate() {
        for b in &svgs[i + 1..] {
            assert_ne!(a, b);
        }
    }
    for (e, svg) in Eyes::ALL.iter().zip(&svgs) {
        let open = !matches!(
            e,
            Eyes::Narrow | Eyes::Closed | Eyes::Heart | Eyes::Star | Eyes::Swirl
        );
        assert_eq!(svg.contains("url(#eyeIris)"), open, "{e:?}");
        assert!(svg.contains("fill=\"#ffffff\""), "{e:?}");
    }
}
