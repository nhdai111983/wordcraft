use serde_json::json;
use wordcraft_doc::Pos;

use super::state;
use crate::{Selection, Session};

/// "a b c" numbered 1–3, a plain line, then "d e" as a list started again at 1.
fn two_lists() -> Session {
    let mut s = Session::new(wordcraft_doc::Document::default());
    s.run("document.setText", &json!({"text": "a\nb\nc\nplain\nd\ne"})).unwrap();
    at(&mut s, 0, 2);
    s.run("para.numbering", &json!({"kind": "numbered"})).unwrap();
    at(&mut s, 4, 5);
    s.run("para.numbering", &json!({"kind": "numbered"})).unwrap();
    at(&mut s, 4, 4);
    s.run("para.restartNumbering", &json!({})).unwrap();
    s
}

fn at(s: &mut Session, a: usize, b: usize) {
    s.sel = Selection { anchor: Pos::body(a, 0), focus: Pos::body(b, 1) };
}

fn value(s: &mut Session, para: usize) -> Option<u32> {
    at(s, para, para);
    state(s).map(|(v, _)| v)
}

#[test]
fn a_list_goes_on_from_the_one_above_it() {
    let mut s = two_lists();
    assert_eq!((value(&mut s, 2), value(&mut s, 4), value(&mut s, 5)), (Some(3), Some(1), Some(2)));
    at(&mut s, 4, 4);
    assert!(state(&s).is_some_and(|(_, can)| can), "there is a list above to go on from");
    s.run("para.continueNumbering", &json!({})).unwrap();
    assert_eq!((value(&mut s, 4), value(&mut s, 5)), (Some(4), Some(5)));
    at(&mut s, 4, 4);
    assert!(s.run("para.continueNumbering", &json!({})).is_err(), "one list now: nothing to join");
    s.run("edit.undo", &json!({})).unwrap();
    assert_eq!(value(&mut s, 4), Some(1));
}

#[test]
fn set_value_counts_on_from_it_and_plain_text_or_bullets_have_none() {
    let mut s = two_lists();
    at(&mut s, 4, 4);
    s.run("para.setNumberingValue", &json!({"value": 7})).unwrap();
    assert_eq!((value(&mut s, 4), value(&mut s, 5), value(&mut s, 2)), (Some(7), Some(8), Some(3)));
    assert_eq!(value(&mut s, 3), None, "a plain paragraph");
    at(&mut s, 3, 3);
    s.run("para.bullets", &json!({})).unwrap();
    assert_eq!(value(&mut s, 3), None, "a bullet");
}
