use about_core::frame::Area;

fn area(x: f32, y: f32, width: f32, height: f32) -> Area {
    Area {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn first_opens_centered_with_the_size_of_the_design() {
    let room = area(0., 0., 1920., 1032.);
    assert_eq!(Area::first(room), area(320., 86., 1280., 860.));
}

#[test]
fn first_leaves_a_margin_where_the_design_does_not_fit() {
    for (width, height) in [(1280., 672.), (1366., 720.), (1536., 816.)] {
        let room = area(0., 48., width, height);
        let first = Area::first(room);
        assert!(first.width <= width * 0.9 && first.height <= height * 0.9);
        assert_eq!(first.within(room), Some(first));
        assert!(first.y > room.y);
    }
}

#[test]
fn a_window_that_still_fits_comes_back_where_it_was() {
    let room = area(-1920., 0., 1920., 1032.);
    let kept = area(-1800., 60., 1000., 700.);
    assert_eq!(kept.within(room), Some(kept));
}

#[test]
fn a_window_past_the_edge_comes_back_whole() {
    let room = area(0., 0., 1920., 1032.);
    let kept = area(-200., -30., 1000., 700.);
    assert_eq!(kept.within(room), Some(area(0., 0., 1000., 700.)));
    let kept = area(1300., 600., 1000., 700.);
    assert_eq!(kept.within(room), Some(area(920., 332., 1000., 700.)));
}

#[test]
fn a_window_too_big_or_out_of_sight_does_not_come_back() {
    let room = area(0., 0., 1280., 672.);
    assert_eq!(area(0., 0., 1536., 600.).within(room), None);
    assert_eq!(area(0., 0., 1000., 700.).within(room), None);
    assert_eq!(area(2000., 0., 1000., 600.).within(room), None);
}
