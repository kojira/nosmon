use nosmon_art::genome::{ElderTrait, LegThickness, NeckLength, Plumage};
use nosmon_art::parts::elder::BEARD_TOP;
use nosmon_art::parts::mouth::MY;
use nosmon_art::parts::ornament_plan::{max_ornaments, plan, slots, Slot};
use nosmon_art::parts::ostrich_parts::ELDER_WHITE;
use nosmon_art::{render_svg, Build, Element, Genome, Lineage, Stage, Types};

fn svg(g: &Genome, stage: Stage, l: Lineage, hint: bool) -> String {
    let t = Types::single(Element::Normal);
    render_svg(g, stage, Build::Nimble, l, t, 50, hint)
}

#[test]
fn lineage_changes_adults_and_elders_only() {
    let g = Genome::from_seed(11);
    for stage in [Stage::Egg, Stage::Larva] {
        let a = svg(&g, stage, Lineage::Standard, false);
        assert_eq!(a, svg(&g, stage, Lineage::Ostrich, false));
    }
    for stage in [Stage::Adult, Stage::Elder] {
        let a = svg(&g, stage, Lineage::Standard, false);
        assert_ne!(a, svg(&g, stage, Lineage::Ostrich, false));
    }
}

#[test]
fn hint_changes_larva_only() {
    let g = Genome::from_seed(12);
    for stage in Stage::ALL {
        let off = svg(&g, *stage, Lineage::Standard, false);
        let on = svg(&g, *stage, Lineage::Standard, true);
        assert_eq!(*stage == Stage::Larva, off != on, "{stage:?}");
    }
}

#[test]
fn ostrich_genes_change_the_drawing() {
    let base = Genome::from_seed(13);
    let a = svg(&base, Stage::Adult, Lineage::Ostrich, false);
    let variants = [
        Genome {
            neck: NeckLength::from_index(base.neck.index() + 1),
            ..base
        },
        Genome {
            plumage: Plumage::from_index(base.plumage.index() + 1),
            ..base
        },
        Genome {
            leg_thickness: LegThickness::from_index(base.leg_thickness.index() + 1),
            ..base
        },
    ];
    for g in variants {
        assert_ne!(a, svg(&g, Stage::Adult, Lineage::Ostrich, false));
    }
}

#[test]
fn ostrich_elder_has_white_neck_and_ruff_not_beard() {
    let g = Genome {
        elder_trait: ElderTrait::Beard,
        ..Genome::from_seed(14)
    };
    let adult = svg(&g, Stage::Adult, Lineage::Ostrich, false);
    let elder = svg(&g, Stage::Elder, Lineage::Ostrich, false);
    assert!(!adult.contains(ELDER_WHITE));
    // White neck path plus the ruff; no beard is drawn on the ostrich line.
    assert_eq!(elder.matches(ELDER_WHITE).count(), 2);
    let standard = svg(&g, Stage::Elder, Lineage::Standard, false);
    assert_eq!(standard.matches(ELDER_WHITE).count(), 1);
}

/// The beard starts below the lowest mouth part (mouths reach MY + 10) and
/// is drawn before the face, so the mouth is painted over it.
#[test]
fn beard_sits_below_mouth_and_under_face() {
    const { assert!(BEARD_TOP >= MY + 12.0) };
    let g = Genome {
        elder_trait: ElderTrait::Beard,
        ..Genome::from_seed(15)
    };
    let s = svg(&g, Stage::Elder, Lineage::Standard, false);
    let beard = s.find(ELDER_WHITE).expect("beard");
    let face = s.rfind("<g transform=\"translate(").expect("face group");
    assert!(beard < face, "beard must be drawn before the face");
}

#[test]
fn ornament_plan_respects_cap_and_slots() {
    for stage in Stage::ALL {
        for p in Element::ALL {
            for s in Element::ALL {
                for pick in 0..3 {
                    let t = Types {
                        primary: *p,
                        secondary: Some(*s),
                    };
                    let pl = plan(t, *stage, pick, &[Slot::LowL]);
                    assert!(pl.placed.len() <= max_ornaments(*stage));
                    assert!(!pl.placed.is_empty());
                    let mut seen = vec![Slot::LowL];
                    for o in &pl.placed {
                        for &sl in slots(o.element, o.k) {
                            let sl = if o.secondary { sl.mirror() } else { sl };
                            assert!(!seen.contains(&sl), "{t:?} {stage:?} reuses {sl:?}");
                            seen.push(sl);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn secondary_ornament_is_kept_when_shown() {
    let t = Types {
        primary: Element::Fire,
        secondary: Some(Element::Flying),
    };
    let pl = plan(t, Stage::Adult, 0, &[]);
    assert!(pl.placed.iter().any(|o| o.secondary));
}

/// Worst case for height and width: longest neck, fullest plumage and the
/// widest build, with every primary/secondary pair and ornament rotation.
#[test]
fn tallest_ostrich_stays_inside_canvas() {
    for seed in 0..3u64 {
        let g = Genome {
            neck: NeckLength::Long,
            plumage: Plumage::Lush,
            leg_thickness: LegThickness::Thick,
            ..Genome::from_seed(seed)
        };
        for stage in [Stage::Adult, Stage::Elder] {
            for p in Element::ALL {
                for s in Element::ALL {
                    let t = Types {
                        primary: *p,
                        secondary: Some(*s),
                    };
                    let svg = render_svg(&g, stage, Build::Sturdy, Lineage::Ostrich, t, 0, false);
                    let pix = nosmon_art::png::render_pixmap(&svg, 64).unwrap();
                    let w = pix.width();
                    for (i, px) in pix.pixels().iter().enumerate() {
                        let (x, y) = (i as u32 % w, i as u32 / w);
                        if x == 0 || y == 0 || x == w - 1 || y == w - 1 {
                            assert_eq!(px.alpha(), 0, "{seed} {stage:?} {t:?} at {x},{y}");
                        }
                    }
                }
            }
        }
    }
}
