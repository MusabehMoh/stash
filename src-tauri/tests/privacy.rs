use copyloot_lib::privacy::{is_private, Markers};

#[test]
fn marked_clips_are_private() {
    assert!(is_private(&Markers { exclude: true, ..Default::default() }));
    assert!(is_private(&Markers { viewer_ignore: true, ..Default::default() }));
    assert!(is_private(&Markers { history: Some(0), ..Default::default() }));
    assert!(!is_private(&Markers { history: Some(1), ..Default::default() }));
    assert!(!is_private(&Markers::default()));
}
