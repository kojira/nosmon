use nosmon_art::sheet_actions::all_actions;
use nosmon_art::Genome;
use nosmon_art::{body_fit, render_action_svg, render_png, render_svg, Action, Build, Element};
use nosmon_art::{Lineage, Stage, Types};

#[test]
fn action_keys_round_trip_and_are_unique() {
    let all = all_actions();
    assert_eq!(all.len(), 13 + 1 + 6 + 1);
    let mut keys: Vec<String> = all.iter().map(|a| a.key()).collect();
    for a in &all {
        assert_eq!(Action::from_key(&a.key()), Some(*a));
    }
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), all.len());
    assert_eq!(Action::from_key("feed:cake"), None);
    assert_eq!(Action::from_key("bath"), Some(Action::Bath));
    assert_eq!(Action::from_key("toilet"), Some(Action::Toilet));
    assert_eq!(Action::from_key("nap"), None);
}

#[test]
fn every_action_renders_the_same_each_time_and_differs_by_action() {
    let g = Genome::from_seed(11);
    let t = Types::single(Element::Fire);
    let creature = render_svg(
        &g,
        Stage::Adult,
        Build::Nimble,
        Lineage::Standard,
        t,
        0,
        false,
    );
    let fit = body_fit(&g, Stage::Adult, Build::Nimble, Lineage::Standard, false);
    let mut seen = std::collections::BTreeSet::new();
    for a in all_actions() {
        let svg = render_action_svg(&creature, fit, a);
        assert_eq!(svg, render_action_svg(&creature, fit, a));
        assert!(seen.insert(svg.clone()), "{a:?} looks like another action");
        let png = render_png(&svg, 128).unwrap();
        assert!(png.starts_with(b"\x89PNG"));
    }
}

/// The bath scales every body into the tub and keeps the mouth above the
/// water, for each stage and lineage.
#[test]
fn bath_fits_every_body_into_the_tub() {
    for seed in 0..200u64 {
        let g = Genome::from_seed(seed);
        let b = Build::from_index(seed as usize);
        for (stage, lineage, hint) in [
            (Stage::Larva, Lineage::Standard, false),
            (Stage::Larva, Lineage::Standard, true),
            (Stage::Adult, Lineage::Standard, false),
            (Stage::Elder, Lineage::Standard, false),
            (Stage::Adult, Lineage::Ostrich, false),
            (Stage::Elder, Lineage::Ostrich, false),
        ] {
            let fit = body_fit(&g, stage, b, lineage, hint);
            assert!(fit.half_w > 20.0 && fit.water_y > 60.0, "{fit:?}");
            let svg = render_svg(
                &g,
                stage,
                b,
                lineage,
                Types::single(Element::Water),
                0,
                hint,
            );
            let bath = render_action_svg(&svg, fit, Action::Bath);
            assert!(bath.contains(r#"<rect x="0" y="0""#));
            let png = render_png(&bath, 64).unwrap();
            assert!(png.starts_with(b"\x89PNG"));
        }
    }
}
