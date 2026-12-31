use stash_lib::store::{Content, Kind, Store};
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
    store.set_pinned(keep, true).unwrap();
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
    store.set_pinned(b, true).unwrap();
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
    store.set_pinned(id, true).unwrap();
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
    store.set_pinned(pinned, true).unwrap();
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
