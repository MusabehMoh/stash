use copyloot_lib::placement::{Placed, Placement, Rect, Screen};

const LEFT: Screen = plain(rect(0, 0, 1920, 1080), 1.0);
const RIGHT: Screen = plain(rect(1920, 0, 2560, 1440), 1.25);

const fn plain(area: Rect, scale: f64) -> Screen {
    Screen { area, work: area, scale }
}

const fn rect(x: i32, y: i32, width: u32, height: u32) -> Rect {
    Rect { x, y, width, height }
}

/// Opens the window, lets the user change it, and returns what is remembered.
fn after_user_leaves_it_at(now: Rect) -> Placement {
    let mut placement = Placement::default();
    let placed = placement.place(&[LEFT], (10, 10)).unwrap();
    placement.learn(placed, Placed { rect: now, zoom: placed.zoom });
    placement
}

#[test]
fn opens_in_the_middle_of_the_screen_with_the_pointer() {
    let placed = Placement::default().place(&[LEFT, RIGHT], (100, 100)).unwrap();
    assert_eq!(placed, Placed { rect: rect(544, 254, 832, 572), zoom: 1.0 });
    // 125% becomes 150%, so that art pixels stay whole.
    let placed = Placement::default().place(&[LEFT, RIGHT], (2000, 100)).unwrap();
    assert_eq!(placed, Placed { rect: rect(2576, 291, 1248, 858), zoom: 1.5 });
}

#[test]
fn an_unchanged_window_keeps_following_the_pointer() {
    let mut placement = Placement::default();
    let placed = placement.place(&[LEFT, RIGHT], (100, 100)).unwrap();
    placement.learn(placed, placed);
    assert_eq!(placement, Placement::default());
    assert_eq!(placement.place(&[LEFT, RIGHT], (2000, 100)).unwrap().rect.x, 2576);
}

#[test]
fn a_new_size_is_remembered_in_the_middle() {
    let placement = after_user_leaves_it_at(rect(544, 254, 1000, 700));
    let placed = placement.place(&[LEFT], (10, 10)).unwrap();
    assert_eq!(placed.rect, rect(460, 190, 1000, 700));
}

#[test]
fn a_new_place_is_remembered_wherever_the_pointer_is() {
    let placement = after_user_leaves_it_at(rect(40, 60, 832, 572));
    let placed = placement.place(&[LEFT, RIGHT], (2000, 100)).unwrap();
    assert_eq!(placed.rect, rect(40, 60, 832, 572));
}

#[test]
fn a_place_on_a_screen_that_is_gone_is_not_used() {
    let placement = after_user_leaves_it_at(rect(2500, 300, 832, 572));
    let placed = placement.place(&[LEFT], (10, 10)).unwrap();
    assert_eq!(placed.rect, rect(544, 254, 832, 572));
}

#[test]
fn a_size_larger_than_the_screen_is_cut_to_fit() {
    let placement = after_user_leaves_it_at(rect(544, 254, 1900, 1000));
    let small = plain(rect(0, 0, 1280, 720), 1.0);
    assert_eq!(placement.place(&[small], (10, 10)).unwrap().rect, rect(0, 0, 1280, 720));
}

#[test]
fn stays_clear_of_the_taskbar() {
    let screen = Screen { work: rect(0, 48, 1280, 672), ..plain(rect(0, 0, 1280, 720), 1.0) };
    // The pointer is on the taskbar, where the tray icon is.
    let placed = Placement::default().place(&[RIGHT, screen], (1200, 10)).unwrap();
    assert_eq!(placed.rect, rect(224, 98, 832, 572));
    let placed = after_user_leaves_it_at(rect(544, 254, 1900, 1000)).place(&[screen], (9, 9));
    assert_eq!(placed.unwrap().rect, rect(0, 48, 1280, 672));
}

#[test]
fn a_window_partly_off_a_large_screen_stays_where_it_was() {
    let large = plain(rect(0, 0, 3840, 2160), 2.0);
    let placement = Placement::parse("corner -900 100");
    assert_eq!(placement.place(&[large], (9, 9)).unwrap().rect, rect(-900, 100, 1664, 1144));
    // Too little of the top bar left to drag it back by.
    let placement = Placement::parse("corner -1600 100");
    assert_eq!(placement.place(&[large], (9, 9)).unwrap().rect.x, 1088);
}

#[test]
fn choices_survive_a_restart() {
    let placement = after_user_leaves_it_at(rect(-300, 60, 1000, 700));
    assert_ne!(placement, Placement::default());
    assert_eq!(Placement::parse(&placement.to_text()), placement);
    assert_eq!(Placement::parse(""), Placement::default());
    assert_eq!(Placement::parse("size NaN 7\ncorner x"), Placement::default());
}
