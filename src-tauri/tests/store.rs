use copyloot_lib::store::{Content, Kind, Store};
use tempfile::TempDir;

fn store() -> (TempDir, Store) {
    let dir = TempDir::new().unwrap();
    let store = Store::open(&dir.path().join("stash.db")).unwrap();
    (dir, store)
}

fn text(s: &str) -> Content {
    Content::Text(s.into())
}

fn copy(store: &Store, s: &str, at: i64) -> i64 {
    store.record(&text(s), at).unwrap().expect("clip was skipped")
}

fn previews(store: &Store, query: &str) -> Vec<String> {
    store.list(query).unwrap().into_iter().map(|c| c.preview).collect()
}

#[test]
fn newest_clip_is_listed_first() {
    let (_dir, store) = store();
    copy(&store, "one", 1);
    copy(&store, "two", 2);
    assert_eq!(previews(&store, ""), ["two", "one"]);
}

#[test]
fn copying_the_same_text_again_moves_it_to_the_top() {
    let (_dir, store) = store();
    copy(&store, "a", 1);
    copy(&store, "b", 2);
    copy(&store, "a", 3);
    assert_eq!(previews(&store, ""), ["a", "b"]);
}

#[test]
fn content_comes_back_exactly() {
    let (_dir, store) = store();
    let words = text("  línea 1\r\n\tb 🎉 ");
    let image = Content::Image { png: vec![0x89, b'P', b'N', b'G', 0, 255], width: 2, height: 3 };
    let words_id = store.record(&words, 1).unwrap().unwrap();
    let image_id = store.record(&image, 2).unwrap().unwrap();
    assert_eq!(store.content(words_id).unwrap(), Some(words));
    assert_eq!(store.content(image_id).unwrap(), Some(image));
    assert_eq!(store.content(999).unwrap(), None);
}

#[test]
fn history_survives_reopening() {
    let (dir, store) = store();
    copy(&store, "still here", 1);
    drop(store);
    let reopened = Store::open(&dir.path().join("stash.db")).unwrap();
    assert_eq!(previews(&reopened, ""), ["still here"]);
}

#[test]
fn search_ignores_case_and_matches_symbols_literally() {
    let (_dir, store) = store();
    copy(&store, "100% done", 1);
    copy(&store, "100 done", 2);
    copy(&store, "École", 3);
    assert_eq!(previews(&store, "%"), ["100% done"]);
    assert_eq!(previews(&store, "éCOLE"), ["École"]);
    assert_eq!(previews(&store, "_"), Vec::<String>::new());
}

#[test]
fn pinned_clips_come_first_and_never_expire() {
    let (_dir, store) = store();
    let keep = copy(&store, "keep me", 1);
    store.set_pinned(keep, true, 0).unwrap();
    for n in 1..=1001 {
        copy(&store, &format!("clip {n}"), 1 + n);
    }
    let shown = previews(&store, "");
    assert_eq!(shown.len(), 1001);
    assert_eq!(shown[0], "keep me");
    assert_eq!(shown[1], "clip 1001");
    assert_eq!(shown[1000], "clip 2");
}

#[test]
fn removed_clip_can_be_restored() {
    let (_dir, store) = store();
    copy(&store, "a", 1);
    let b = copy(&store, "b", 2);
    copy(&store, "c", 3);
    store.set_pinned(b, true, 0).unwrap();
    let before = store.list("").unwrap();
    store.remove(b).unwrap();
    assert_eq!(previews(&store, ""), ["c", "a"]);
    store.restore(b).unwrap();
    assert_eq!(store.list("").unwrap(), before);
}

#[test]
fn copying_a_removed_clip_again_shows_it_once() {
    let (_dir, store) = store();
    let id = copy(&store, "again", 1);
    store.set_pinned(id, true, 0).unwrap();
    store.remove(id).unwrap();
    copy(&store, "again", 2);
    store.restore(id).unwrap();
    let clips = store.list("").unwrap();
    assert_eq!(clips.len(), 1);
    assert_eq!((clips[0].used_at, clips[0].pinned), (2, false));
}

#[test]
fn forget_removed_makes_removal_final() {
    let (_dir, store) = store();
    let gone = copy(&store, "gone", 1);
    copy(&store, "stays", 2);
    store.remove(gone).unwrap();
    store.forget_removed().unwrap();
    store.restore(gone).unwrap();
    assert_eq!(previews(&store, ""), ["stays"]);
    assert_eq!(store.content(gone).unwrap(), None);
}

#[test]
fn clear_keeps_pinned_clips() {
    let (_dir, store) = store();
    let pinned = copy(&store, "pinned", 1);
    copy(&store, "b", 2);
    copy(&store, "c", 3);
    store.set_pinned(pinned, true, 0).unwrap();
    assert_eq!(store.clear().unwrap(), 2);
    assert_eq!(previews(&store, ""), ["pinned"]);
}

#[test]
fn oversized_and_blank_clips_are_skipped() {
    let (_dir, store) = store();
    let image = |bytes| Content::Image { png: vec![7; bytes], width: 1, height: 1 };
    assert_eq!(store.record(&text(" \n"), 1).unwrap(), None);
    assert_eq!(store.record(&text(&"x".repeat(1_048_577)), 2).unwrap(), None);
    assert_eq!(store.record(&image(20_971_521), 3).unwrap(), None);
    assert!(store.record(&text(&"x".repeat(1_048_576)), 4).unwrap().is_some());
    assert!(store.record(&image(20_971_520), 5).unwrap().is_some());
}

#[test]
fn using_a_clip_moves_it_to_the_top() {
    let (_dir, store) = store();
    let a = copy(&store, "a", 1);
    copy(&store, "b", 2);
    store.touch(a, 3).unwrap();
    assert_eq!(previews(&store, ""), ["a", "b"]);
}

#[test]
fn clips_know_their_kind() {
    let (_dir, store) = store();
    copy(&store, "https://docs.rs", 1);
    copy(&store, "#fff", 2);
    store.record(&Content::Image { png: vec![1], width: 1280, height: 720 }, 3).unwrap();
    let clips = store.list("").unwrap();
    assert_eq!(
        clips.iter().map(|c| c.kind).collect::<Vec<_>>(),
        [Kind::Image, Kind::Color, Kind::Link]
    );
    assert_eq!(clips[0].preview, "Image 1280 × 720");
}

#[test]
fn unpinning_an_old_clip_keeps_it_when_the_history_is_full() {
    let (_dir, store) = store();
    let old = copy(&store, "old favourite", 1);
    store.set_pinned(old, true, 2).unwrap();
    for i in 0..1000 {
        copy(&store, &format!("clip {i}"), 10 + i);
    }
    store.set_pinned(old, false, 5000).unwrap();
    copy(&store, "one more", 5001);
    assert_eq!(previews(&store, "")[..2], ["one more", "old favourite"]);
}

#[test]
fn a_removed_clip_does_not_push_out_another() {
    let (_dir, store) = store();
    let ids: Vec<i64> = (0..1000).map(|i| copy(&store, &format!("clip {i}"), i)).collect();
    store.remove(ids[500]).unwrap();
    copy(&store, "one more", 2000);
    assert_eq!(previews(&store, "clip 0"), ["clip 0"]);
}

#[test]
fn a_damaged_history_is_set_aside_and_a_new_one_starts() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("stash.db");
    let damaged = b"this is not a database ".repeat(400);
    std::fs::write(&path, &damaged).unwrap();
    let store = Store::open(&path).unwrap();
    copy(&store, "works again", 1);
    assert_eq!(previews(&store, ""), ["works again"]);
    let kept = store.damaged_file().expect("the damaged file is reported");
    assert_eq!(std::fs::read(kept).unwrap(), damaged);
}

#[test]
fn clips_from_the_old_app_are_brought_over_even_while_it_is_open() {
    let (dir, old) = store();
    let keep = copy(&old, "pinned", 1);
    old.set_pinned(keep, true, 1).unwrap();
    copy(&old, "just copied", 2);
    let new = Store::open_or_bring_over(&dir.path().join("new.db"), &dir.path().join("stash.db"));
    let new = new.unwrap();
    assert_eq!(previews(&new, ""), ["pinned", "just copied"]);
    assert!(new.list("pinned").unwrap()[0].pinned);
    copy(&new, "only in the new app", 3);
    assert_eq!(previews(&old, ""), ["pinned", "just copied"]);
}

#[test]
fn old_clips_are_brought_over_only_once() {
    let (dir, old) = store();
    copy(&old, "old", 1);
    let path = dir.path().join("new.db");
    let open = || Store::open_or_bring_over(&path, &dir.path().join("stash.db")).unwrap();
    open().clear().unwrap();
    assert_eq!(previews(&open(), ""), Vec::<String>::new());
}

#[test]
fn without_an_old_app_the_history_starts_empty() {
    let dir = TempDir::new().unwrap();
    let old = dir.path().join("stash.db");
    let store = Store::open_or_bring_over(&dir.path().join("new.db"), &old).unwrap();
    assert_eq!(previews(&store, ""), Vec::<String>::new());
    assert!(!old.exists());
}

#[test]
fn a_damaged_old_history_is_reported_and_left_alone() {
    let dir = TempDir::new().unwrap();
    let old = dir.path().join("stash.db");
    let damaged = b"this is not a database ".repeat(400);
    std::fs::write(&old, &damaged).unwrap();
    let store = Store::open_or_bring_over(&dir.path().join("new.db"), &old).unwrap();
    copy(&store, "works", 1);
    assert_eq!(store.damaged_file(), Some(old.as_path()));
    assert_eq!(std::fs::read(&old).unwrap(), damaged);
}

#[test]
fn a_half_finished_move_is_started_again() {
    let (dir, old) = store();
    copy(&old, "old", 1);
    std::fs::write(dir.path().join("new.part.db"), "cut off").unwrap();
    let path = dir.path().join("new.db");
    let new = Store::open_or_bring_over(&path, &dir.path().join("stash.db")).unwrap();
    assert_eq!(previews(&new, ""), ["old"]);
    assert!(!dir.path().join("new.part.db").exists());
}

#[test]
fn a_copy_that_breaks_off_leaves_no_clips_behind() {
    let (dir, old) = store();
    for n in 0..200 {
        copy(&old, &format!("{n} {}", "long clip ".repeat(400)), n);
    }
    drop(old);
    let path = dir.path().join("stash.db");
    let mut bytes = std::fs::read(&path).unwrap();
    let half = bytes.len() / 2;
    bytes[half..].fill(0xFF);
    std::fs::write(&path, &bytes).unwrap();
    let new = dir.path().join("new.db");
    assert!(Store::open_or_bring_over(&new, &path).is_err());
    assert!(!dir.path().join("new.part.db").exists());
    assert!(!new.exists(), "the next start can try again");
}
