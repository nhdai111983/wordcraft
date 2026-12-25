//! NexusOffice: Replace keeps the capitals of the text it replaces; Select Text with Similar
//! Formatting keeps to text that looks the same.

use serde_json::Value;

use super::*;

fn doc(text: &str) -> Session {
    let mut s = s();
    run(&mut s, "document.setText", json!({"text": text}));
    s
}

fn replaced(text_in: &str, params: Value) -> String {
    let mut s = doc(text_in);
    run(&mut s, "edit.replaceAll", params);
    text(&s)
}

/// The decomposed (NFD) form of the Vietnamese letters these tests use.
fn nfd(t: &str) -> String {
    let pairs = [
        ('ử', "u\u{31B}\u{309}"),
        ('Ử', "U\u{31B}\u{309}"),
        ('à', "a\u{300}"),
        ('À', "A\u{300}"),
        ('ấ', "a\u{302}\u{301}"),
        ('Ấ', "A\u{302}\u{301}"),
        ('ờ', "o\u{31B}\u{300}"),
        ('Ờ', "O\u{31B}\u{300}"),
    ];
    t.chars().map(|c| pairs.iter().find(|(p, _)| *p == c).map_or_else(|| c.to_string(), |(_, d)| (*d).to_string())).collect()
}

#[test]
fn replace_all_keeps_a_sentences_capital_and_all_capitals() {
    let source = "Cửa hàng Hà Nội, cửa hàng Huế, CỬA HÀNG";
    let mut s = doc(source);
    let steps = s.undo_labels().len();
    assert_eq!(run(&mut s, "edit.replaceAll", json!({"text": "cửa hàng", "with": "chi nhánh"}))["replaced"], 3);
    assert_eq!(text(&s), "Chi nhánh Hà Nội, chi nhánh Huế, CHI NHÁNH");
    assert_eq!(s.undo_labels().len(), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(text(&s), source, "one undo step");
}

#[test]
fn accented_first_letters_become_capitals_composed_and_decomposed() {
    for (with, first, all) in [("đại lý", "Đại lý", "ĐẠI LÝ"), ("ấn phẩm", "Ấn phẩm", "ẤN PHẨM"), ("ờ", "Ờ", "Ờ")] {
        let source = "Cửa hàng, cửa hàng, CỬA HÀNG";
        assert_eq!(replaced(source, json!({"text": "cửa hàng", "with": with})), format!("{first}, {with}, {all}"));
    }
    let got = replaced(&nfd("Cửa hàng, cửa hàng, CỬA HÀNG"), json!({"text": nfd("cửa hàng"), "with": nfd("ấn ờ")}));
    assert_eq!(got, nfd("Ấn ờ, ấn ờ, ẤN Ờ"));
    let got = replaced(&nfd("Ấn, ấn, ẤN"), json!({"text": nfd("ấn"), "with": "đơn"}));
    assert_eq!(got, "Đơn, đơn, ĐƠN", "the marks of the match are no letters");
}

/// Match case, a capital in the replacement, wildcards and a regex insert exactly what was typed.
#[test]
fn an_exact_replacement_is_inserted_as_typed() {
    let source = "Cat cat CAT";
    for (params, want) in [
        (json!({"text": "cat", "with": "dog", "matchCase": true}), "Cat dog CAT"),
        (json!({"text": "cat", "with": "Dog"}), "Dog Dog Dog"),
        (json!({"text": "cat", "with": "iPad"}), "iPad iPad iPad"),
        (json!({"text": "[Cc]at", "with": "dog", "wildcards": true}), "dog dog CAT"),
        (json!({"text": "cat", "with": "dog", "regex": true}), "dog dog dog"),
    ] {
        assert_eq!(replaced(source, params.clone()), want, "{params}");
    }
}

#[test]
fn a_single_capital_letter_is_a_first_capital_not_all_capitals() {
    assert_eq!(replaced("Ở nhà", json!({"text": "ở", "with": "tại"})), "Tại nhà");
}

/// Special codes keep their meaning in every case, and the text they bring in keeps its own.
#[test]
fn special_codes_are_not_changed() {
    assert_eq!(replaced("Cat CAT", json!({"text": "cat", "with": "a^pb^tc"})), "A\nb\tc A\nB\tC");
    assert_eq!(replaced("Cat cat", json!({"text": "cat", "with": "^& và chó"})), "Cat và chó cat và chó");
    let mut s = doc("Cat CAT");
    s.clipboard_text = "clip".into();
    run(&mut s, "edit.replaceAll", json!({"text": "cat", "with": "^c x"}));
    assert_eq!(text(&s), "clip x clip X");
}

/// The Replace button and tracked changes insert the same text as Replace All.
#[test]
fn a_single_replace_and_a_tracked_one_follow_the_case_too() {
    let mut s = doc("Cửa hàng Huế");
    run(&mut s, "edit.replace", json!({"text": "cửa hàng", "with": "chi nhánh"}));
    run(&mut s, "edit.replace", json!({"text": "cửa hàng", "with": "chi nhánh"}));
    assert_eq!(text(&s), "Chi nhánh Huế");
    let mut s = doc("Cửa hàng Huế");
    run(&mut s, "review.trackChanges", json!({"value": true}));
    run(&mut s, "edit.replaceAll", json!({"text": "cửa hàng", "with": "chi nhánh"}));
    run(&mut s, "review.acceptAll", json!({}));
    assert_eq!(text(&s), "Chi nhánh Huế");
}

/// The selection never takes in text that looks different: a title and plain text far below are
/// not selected with the headings and bold words between them.
#[test]
fn select_similar_stops_where_the_look_changes() {
    let mut s = doc("Tên sách\nMở đầu\nThân bài\nKết luận");
    run(&mut s, "caret.docStart", json!({}));
    run(&mut s, "para.heading1", json!({}));
    let r = run(&mut s, "select.similar", json!({}));
    assert_eq!((s.selected_text().trim(), &r["elsewhere"]), ("Tên sách", &json!(0)), "the heading only");
    // Two plain paragraphs, a heading, a plain one: the two touching ones, and one place more.
    run(&mut s, "document.setText", json!({"text": "Một\nHai\nTiêu đề\nBa"}));
    run(&mut s, "edit.find", json!({"text": "Tiêu đề"}));
    run(&mut s, "para.heading1", json!({}));
    run(&mut s, "caret.docStart", json!({}));
    let r = run(&mut s, "select.similar", json!({}));
    let picked = s.selected_text();
    assert!(picked.contains("Một") && picked.contains("Hai") && !picked.contains("Tiêu đề"), "{picked:?}");
    assert_eq!(r["elsewhere"], 1);
}

/// A caret at the end of the text (just after typing it, or at the end of the document) is in
/// that stretch too: it is selected, not reported as found only elsewhere.
#[test]
fn select_similar_takes_the_stretch_the_caret_ends() {
    let mut s = doc("Tên sách\nMở đầu");
    run(&mut s, "caret.docStart", json!({}));
    run(&mut s, "para.heading1", json!({}));
    run(&mut s, "caret.end", json!({}));
    let r = run(&mut s, "select.similar", json!({}));
    assert_eq!((s.selected_text().trim(), &r["elsewhere"]), ("Tên sách", &json!(0)));
    run(&mut s, "caret.docEnd", json!({}));
    let r = run(&mut s, "select.similar", json!({}));
    assert_eq!((s.selected_text().trim(), &r["elsewhere"]), ("Mở đầu", &json!(0)));
}
