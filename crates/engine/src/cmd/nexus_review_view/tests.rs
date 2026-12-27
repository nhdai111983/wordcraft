use serde_json::{Value, json};
use wordcraft_doc::Pos;

use crate::Session;

fn run(s: &mut Session, id: &str, v: Value) -> Value {
    s.run(id, &v).unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// "Giá cũ là 100" with "cũ" deleted, " mới" inserted and "100" made larger, all tracked.
fn tracked() -> Session {
    let mut s = Session::new(wordcraft_doc::Document::default());
    run(&mut s, "document.setText", json!({"text": "Gia cu la 100"}));
    run(&mut s, "review.trackChanges", json!({"value": true}));
    run(&mut s, "select.text", json!({"text": "100"}));
    run(&mut s, "format.size", json!({"size": 40}));
    run(&mut s, "select.text", json!({"text": "cu"}));
    run(&mut s, "text.delete", json!({}));
    s.sel = crate::Selection::caret(Pos::body(0, 6));
    run(&mut s, "text.insert", json!({"text": "XYZ"}));
    s
}

/// The room between two offsets of the first paragraph on the page.
fn room(s: &mut Session, a: usize, b: usize) -> f32 {
    let l = s.layout();
    let x = |off| l.caret(&Pos::body(0, off)).map_or(f32::NAN, |c| c.x);
    x(b) - x(a)
}

/// Where the tracked document's "cu" (deleted) and "XYZ" (inserted) are.
const DELETED: (usize, usize) = (4, 6);
const INSERTED: (usize, usize) = (6, 9);

#[test]
fn each_view_shows_its_own_text() {
    let mut s = tracked();
    assert_eq!(s.doc.para_at(&Pos::body(0, 0)).unwrap().text, "Gia cuXYZ la 100");
    for (view, deleted, inserted) in [("all", true, true), ("simple", false, true), ("noMarkup", false, true), ("original", true, false)] {
        assert_eq!(run(&mut s, "review.markup", json!({"value": view}))["value"], view);
        assert_eq!(room(&mut s, DELETED.0, DELETED.1) > 3.0, deleted, "{view}: the deleted text");
        assert_eq!(room(&mut s, INSERTED.0, INSERTED.1) > 3.0, inserted, "{view}: the inserted text");
    }
}

#[test]
fn the_original_has_the_old_formatting_and_leaves_the_document_alone() {
    let mut s = tracked();
    let before = s.doc.clone();
    let large = room(&mut s, 13, 16);
    run(&mut s, "review.markup", json!({"value": "original"}));
    assert!(room(&mut s, 13, 16) < large, "100 was smaller");
    let shown = s.page_document().para_at(&Pos::body(0, 0)).unwrap().clone();
    assert!(shown.props_of_char(14).fmt_change.is_none() && shown.props_of_char(4).del.is_none());
    assert_eq!(s.doc, before, "only the view changed");
    run(&mut s, "review.markup", json!({"value": "all"}));
    assert_eq!(s.page_document(), &s.doc);
}

#[test]
fn a_tracked_edit_in_the_original_view_is_shown() {
    let mut s = tracked();
    run(&mut s, "review.markup", json!({"value": "original"}));
    run(&mut s, "select.text", json!({"text": "la"}));
    assert_eq!(s.review_view(), "original", "selecting is not editing");
    run(&mut s, "text.delete", json!({}));
    assert_eq!(s.review_view(), "all");
}

#[test]
fn an_unknown_view_is_refused() {
    let mut s = tracked();
    assert!(s.run("review.markup", &json!({"value": "final"})).is_err());
    assert_eq!(s.review_view(), "all");
}

/// What goes out holds what the view shows: no gap where a word was deleted, and the original
/// text while that is the view.
#[test]
fn print_and_pictures_follow_the_view() {
    let mut s = tracked();
    let room = |o: &super::Output<'_>, (a, b): (usize, usize)| {
        let x = |off| o.layout.caret(&Pos::body(0, off)).map_or(f32::NAN, |c| c.x);
        x(b) - x(a) > 3.0
    };
    let shown = |s: &Session| {
        let (print, marked, picture) = (s.output(false), s.output(true), s.picture_output(false));
        [&print, &marked, &picture].map(|o| (room(o, DELETED), room(o, INSERTED), o.display.markup))
    };
    let (fin, all, original) = ((false, true, false), (true, true, true), (true, false, false));
    assert_eq!(shown(&s), [fin, all, all], "All Markup on screen: a print is still the final text");
    for (view, want) in [("noMarkup", [fin, all, fin]), ("simple", [fin, all, fin]), ("original", [original, all, original])] {
        run(&mut s, "review.markup", json!({"value": view}));
        assert_eq!(shown(&s), want, "{view}");
    }
}
