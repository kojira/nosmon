use nosmon_art::png::render_pixmap;
use nosmon_art::{
    clean_portrait, portrait_fit, portrait_svg, render_png, render_portrait_action_svg, Action,
    CleanError, Food, StatusBars, PORTRAIT_SIZE,
};
use resvg::tiny_skia::Pixmap;

/// A white 300x300 picture with a red ring (white inside) in the middle.
fn generated() -> Vec<u8> {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 300" width="300" height="300"><rect width="300" height="300" fill="#ffffff"/><circle cx="150" cy="150" r="50" fill="#ffffff" stroke="#d04040" stroke-width="12"/></svg>"##;
    render_png(svg, 300).unwrap()
}

#[test]
fn cleaning_clears_the_outer_white_and_squares_the_creature() {
    let png = clean_portrait(&generated()).unwrap();
    let p = Pixmap::decode_png(&png).unwrap();
    assert_eq!((p.width(), p.height()), (PORTRAIT_SIZE, PORTRAIT_SIZE));
    let at = |x: u32, y: u32| p.pixel(x, y).unwrap();
    assert_eq!(at(2, 2).alpha(), 0, "corner is clear");
    assert_eq!(at(256, 256).alpha(), 255, "white inside the ring stays");
    // the ring fills the square up to the margin
    assert!(at(256, 40).alpha() > 200, "top of the ring near the margin");
    assert_eq!(at(256, 20).alpha(), 0);
}

#[test]
fn cleaning_refuses_a_blank_picture_or_one_without_white() {
    let blank = render_png(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="#ffffff"/></svg>"##,
        64,
    )
    .unwrap();
    assert_eq!(clean_portrait(&blank), Err(CleanError::NoCreature));
    let full = render_png(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="#336699"/></svg>"##,
        64,
    )
    .unwrap();
    assert_eq!(clean_portrait(&full), Err(CleanError::NoBackground));
    assert_eq!(clean_portrait(b"not a png"), Err(CleanError::NotPng));
}

#[test]
fn the_portrait_goes_into_the_creature_canvas_as_an_image() {
    let png = clean_portrait(&generated()).unwrap();
    let svg = portrait_svg(&png);
    assert!(svg.contains("<image ") && svg.contains("href=\"data:image/png;base64,"));
    let p = render_pixmap(&svg, 256).unwrap();
    assert!(p.pixel(128, 116).unwrap().alpha() > 0, "the image is drawn");
    let fit = portrait_fit(&png).unwrap();
    assert!(fit.face.is_none());
    assert!((fit.cx - 128.0).abs() < 2.0, "{fit:?}");
    assert!(fit.top < fit.torso_y && fit.torso_y < fit.ground, "{fit:?}");
}

#[test]
fn portrait_actions_keep_their_props_and_never_cover_the_face() {
    let png = clean_portrait(&generated()).unwrap();
    for a in [
        Action::Feed(Food::Fish),
        Action::Bath,
        Action::Status(StatusBars::Hatched([80, 60, 100, 20, 40])),
    ] {
        let svg = render_portrait_action_svg(&png, a).unwrap();
        assert!(svg.contains("<image "), "{a:?}");
        render_png(&svg, 128).unwrap();
    }
    // resting: a cushion and zzz, but no sleep mask
    let rest = render_portrait_action_svg(&png, Action::Rest).unwrap();
    assert!(rest.contains("<image ") && rest.contains("#5a5fb8"));
    assert!(!rest.contains("#7f8fd8"), "no sleep mask on a portrait");
    assert!(render_portrait_action_svg(b"nope", Action::Rest).is_none());
}
