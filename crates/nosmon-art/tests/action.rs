use nosmon_art::sheet_actions::all_actions;
use nosmon_art::{render_action_svg, render_png, render_svg, Action, Build, Element, Genome};
use nosmon_art::{Lineage, Stage, Types};

#[test]
fn action_keys_round_trip_and_are_unique() {
    let all = all_actions();
    assert_eq!(all.len(), 13 + 1 + 6);
    let mut keys: Vec<String> = all.iter().map(|a| a.key()).collect();
    for a in &all {
        assert_eq!(Action::from_key(&a.key()), Some(*a));
    }
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), all.len());
    assert_eq!(Action::from_key("feed:cake"), None);
    assert_eq!(Action::from_key("bath"), None);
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
    let mut seen = std::collections::BTreeSet::new();
    for a in all_actions() {
        let svg = render_action_svg(&creature, a);
        assert_eq!(svg, render_action_svg(&creature, a));
        assert!(seen.insert(svg.clone()), "{a:?} looks like another action");
        let png = render_png(&svg, 128).unwrap();
        assert!(png.starts_with(b"\x89PNG"));
    }
}
