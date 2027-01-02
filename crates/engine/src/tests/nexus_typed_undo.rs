//! NexusOffice: a syllable that a Vietnamese keyboard mends while it is typed never comes back half made,
//! and what Backspace took comes back.

use super::*;

/// `<` is Backspace, anything else is typed as it stands.
const TELEX: [&str; 23] = ["V", "i", "e", "<", "ê", "t", "<", "<", "ệt", " ", "N", "a", "m", " ", "d", "<", "đ", "e", "p", "<", "<", "ẹp", " "];
/// VNI: `Vie65t` and `d9ep5`.
const VNI: [&str; 19] = ["V", "i", "e", "<", "ê", "<", "ệ", "t", " ", "d", "<", "đ", "e", "p", "<", "<", "ẹ", "p", " "];

fn send(s: &mut Session, acts: &[&str]) {
    for act in acts {
        match *act {
            "<" => run(s, "text.backspace", json!({})),
            text => run(s, "text.insert", json!({"text": text})),
        };
    }
}

fn here(s: &Session) -> String {
    s.doc.para_at(&s.sel.focus).map(|p| p.text.to_string()).unwrap_or_default()
}

/// The paragraph with the caret after each Undo, the last first, until `depth` steps are left.
fn undone(s: &mut Session, depth: usize) -> Vec<String> {
    let mut out = Vec::new();
    while s.undo_depth() > depth {
        run(s, "edit.undo", json!({}));
        out.push(here(s));
    }
    out
}

#[test]
fn a_mended_syllable_undoes_like_plain_typing() {
    for (acts, last) in [(TELEX.as_slice(), "Việt Nam đẹp "), (VNI.as_slice(), "Việt đẹp ")] {
        let mut keyboard = s();
        send(&mut keyboard, acts);
        assert_eq!(here(&keyboard), last);
        let mut plain = s();
        send(&mut plain, &last.chars().map(|c| c.to_string()).collect::<Vec<_>>().iter().map(String::as_str).collect::<Vec<_>>());
        let steps = undone(&mut keyboard, 0);
        assert_eq!(steps, undone(&mut plain, 0));
        for _ in &steps {
            run(&mut keyboard, "edit.redo", json!({}));
        }
        assert_eq!(here(&keyboard), last);
    }
}

/// Until typing goes on, a Backspace is undone by itself, however many there were.
#[test]
fn undo_right_after_backspaces_brings_back_what_they_took() {
    let passage = "Một đoạn văn dài vừa gõ xong";
    for presses in [3, 20] {
        let mut s = s();
        for letter in passage.chars() {
            send(&mut s, &[letter.to_string().as_str()]);
        }
        let typed = s.undo_depth();
        send(&mut s, &vec!["<"; presses]);
        assert_eq!(here(&s).chars().count(), passage.chars().count() - presses);
        assert_eq!(undone(&mut s, typed).last().map(String::as_str), Some(passage));
    }
}

/// More than a syllable taken back is a deletion, and typing on doesn't hide it.
#[test]
fn typing_on_after_many_backspaces_folds_nothing() {
    for (presses, folds) in [(8, true), (9, false)] {
        let mut s = s();
        send(&mut s, &["abcdefghijkl"]);
        send(&mut s, &vec!["<"; presses]);
        send(&mut s, &["x"]);
        assert_eq!(s.undo_depth() == 1, folds, "{presses}");
        assert_eq!(undone(&mut s, 0).contains(&"abcdefghijkl".to_owned()), !folds);
    }
}

#[test]
fn backspaces_past_the_typing_fold_nothing() {
    let mut s = s();
    send(&mut s, &["cũ"]);
    run(&mut s, "caret.left", json!({}));
    run(&mut s, "caret.right", json!({}));
    let depth = s.undo_depth();
    send(&mut s, &["a", "<", "<", "b"]);
    assert_eq!(here(&s), "cb");
    assert_eq!(undone(&mut s, depth), ["c", "cũ", "cũa", "cũ"]);
    // Taking back all that was typed, and no more, does.
    send(&mut s, &["x", "<", "y"]);
    assert_eq!(undone(&mut s, depth), ["cũ"]);
}

/// A caret that went away and came back, or an Undo, ends what typing may go on from.
#[test]
fn something_else_between_folds_nothing() {
    for between in [["caret.left", "caret.right"], ["edit.undo", "edit.redo"]] {
        let mut s = s();
        send(&mut s, &["a", "b", "<"]);
        for id in between {
            run(&mut s, id, json!({}));
        }
        send(&mut s, &["c"]);
        assert_eq!(undone(&mut s, 0), ["a", "ab", ""], "{between:?}");
    }
}

#[test]
fn a_moved_caret_ends_the_typing() {
    let mut s = s();
    send(&mut s, &["a", "b", "c"]);
    run(&mut s, "caret.left", json!({}));
    send(&mut s, &["<"]);
    assert_eq!(here(&s), "ac");
    assert_eq!(undone(&mut s, 0), ["abc", ""]);
    // So does a selection made without moving there by key.
    send(&mut s, &["a", "b"]);
    s.sel = crate::Selection::caret(wordcraft_doc::Pos { off: 1, ..s.sel.focus.clone() });
    send(&mut s, &["<"]);
    assert_eq!(here(&s), "b");
    assert_eq!(undone(&mut s, 0), ["ab", ""]);
}

/// "ễ" as a letter and its marks, which Backspace takes together.
#[test]
fn letters_with_separate_marks_join_too() {
    let mut s = s();
    send(&mut s, &["N", "g", "u", "y", "e\u{302}", "n", "<", "<", "e\u{302}\u{303}n"]);
    assert_eq!(here(&s), "Nguye\u{302}\u{303}n");
    assert_eq!(undone(&mut s, 0), [""]);
    send(&mut s, &["e", "\u{302}", "\u{303}", "<", "ễ"]);
    assert_eq!(here(&s), "ễ");
    assert_eq!(undone(&mut s, 0), [""]);
}

#[test]
fn typing_in_a_cell_a_header_a_note_or_a_text_box_joins_too() {
    for (id, params) in [
        ("insert.table", json!({"rows": 2, "cols": 2})),
        ("insert.editHeader", json!({})),
        ("references.footnote", json!({})),
        ("insert.textBox", json!({})),
    ] {
        let mut s = s();
        send(&mut s, &["chữ"]);
        run(&mut s, id, params);
        let (depth, before) = (s.undo_depth(), here(&s));
        send(&mut s, &TELEX);
        assert!(here(&s).contains("Việt Nam đẹp "), "{id}: {}", here(&s));
        assert_eq!(undone(&mut s, depth), [before], "{id}");
    }
}

#[test]
fn tracked_typing_ends_as_it_did() {
    let typed = |apart: bool| {
        let mut s = s();
        send(&mut s, &["cũ "]);
        run(&mut s, "review.trackChanges", json!({"value": true}));
        for act in TELEX.iter().chain(&["<"; 15]).chain(&["m", "ơ", "<", "ớ"]) {
            if apart && *act == "<" {
                s.close_typing();
            }
            send(&mut s, &[act]);
        }
        s
    };
    let (joined, apart) = (typed(false), typed(true));
    assert!(joined.undo_depth() < apart.undo_depth());
    assert_eq!(joined.sel, apart.sel);
    let shown = |s: &Session| {
        let p = s.doc.para_at(&s.sel.focus).unwrap();
        (p.text.to_string(), p.runs.iter().map(|r| (r.len, r.props.ins.is_some(), r.props.del.is_some())).collect::<Vec<_>>())
    };
    assert_eq!(shown(&joined), shown(&apart));
}

#[test]
fn an_autocorrection_is_still_undone_by_itself() {
    let mut s = s();
    send(&mut s, &["t", "e", "<", "e", "h", "<", "<", "h", "e"]);
    send(&mut s, &[" ", "t", "e", "h", " "]);
    let corrected = here(&s);
    assert_eq!(corrected.to_lowercase(), "the the ");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(here(&s).to_lowercase(), "the teh ", "the correction alone");
}
