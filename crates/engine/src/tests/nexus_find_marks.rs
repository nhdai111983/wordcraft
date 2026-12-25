//! NexusOffice: Find without diacritics ("nguyen van uoc" finds "Nguyễn Văn Ước").

use super::*;

/// The texts the matches of the last search cover, read back from the document.
fn matched(s: &Session, found: &serde_json::Value) -> Vec<String> {
    let all = text(s);
    let off = |v: &serde_json::Value| v["off"].as_u64().unwrap() as usize;
    found["matches"].as_array().unwrap().iter().map(|m| all[off(&m["start"])..off(&m["end"])].to_string()).collect()
}

fn doc_with(t: &str) -> Session {
    let mut s = s();
    run(&mut s, "document.setText", json!({"text": t}));
    s
}

/// "Nguyễn Văn Ước" with every mark a character of its own.
const DECOMPOSED: &str = "Nguye\u{302}\u{303}n Va\u{306}n U\u{31B}o\u{31B}\u{301}c";

#[test]
fn a_query_without_marks_finds_marked_letters() {
    let mut s = doc_with(&format!("🙂 Nguyễn Văn Ước, {DECOMPOSED}; nguyen van uoc. Nguyên vẫn được."));
    let r = run(&mut s, "edit.find", json!({"text": "nguyen van uoc"}));
    assert_eq!(matched(&s, &r), ["Nguyễn Văn Ước", DECOMPOSED, "nguyen van uoc"]);
    // The whole last letter is taken, its marks included, and đ is a d.
    let mut s = doc_with("Đường đi, d\u{75}\u{31B}\u{6F}\u{31B}\u{300}ng, đa\u{301}");
    let r = run(&mut s, "edit.find", json!({"text": "duong"}));
    assert_eq!(matched(&s, &r), ["Đường", "d\u{75}\u{31B}\u{6F}\u{31B}\u{300}ng"]);
    let r = run(&mut s, "edit.find", json!({"text": "da"}));
    assert_eq!(matched(&s, &r), ["đa\u{301}"]);
    // The other options still hold.
    let mut s = doc_with("Hà hà hàng");
    assert_eq!(run(&mut s, "edit.find", json!({"text": "ha", "matchCase": true}))["count"], 2);
    assert_eq!(run(&mut s, "edit.find", json!({"text": "ha", "matchCase": false, "wholeWord": true}))["count"], 2);
}

#[test]
fn a_query_with_a_mark_compares_the_marks_in_either_spelling() {
    let t = format!("Nguyễn {DECOMPOSED} Nguyên nguyen số sô\u{301} so");
    let mut s = doc_with(&t);
    // Precomposed and decomposed queries find both spellings, and nothing else.
    for query in ["nguyễn", "nguye\u{302}\u{303}n"] {
        let r = run(&mut s, "edit.find", json!({"text": query}));
        assert_eq!(matched(&s, &r), ["Nguyễn", "Nguye\u{302}\u{303}n"], "{query}");
    }
    let r = run(&mut s, "edit.find", json!({"text": "số"}));
    assert_eq!(matched(&s, &r), ["số", "sô\u{301}"]);
    // A plain letter in a query that has marks elsewhere is that plain letter: it doesn't take
    // the first half of a decomposed one.
    let mut s = doc_with("đa đa\u{301} đá");
    let r = run(&mut s, "edit.find", json!({"text": "đa"}));
    assert_eq!(matched(&s, &r), ["đa"]);
}

#[test]
fn match_diacritics_turns_it_off_and_patterns_stay_exact() {
    let t = "Uoc Ước U\u{31B}o\u{31B}\u{301}c";
    let mut s = doc_with(t);
    let r = run(&mut s, "edit.find", json!({"text": "uoc", "matchDiacritics": true}));
    assert_eq!(matched(&s, &r), ["Uoc"]);
    // The choice stays for the next search, as the other options do.
    assert_eq!(run(&mut s, "edit.find", json!({"text": "uoc"}))["count"], 1);
    assert_eq!(run(&mut s, "edit.find", json!({"text": "uoc", "matchDiacritics": false}))["count"], 3);
    let mut s = doc_with(t);
    assert_eq!(run(&mut s, "edit.find", json!({"text": "[Uu]oc", "regex": true}))["count"], 1);
    let mut s = doc_with(t);
    assert_eq!(run(&mut s, "edit.find", json!({"text": "Uoc", "wildcards": true}))["count"], 1);
}

/// "ban", "bàn", "bán" and "bạn" are four words: Replace compares diacritics unless it is told not
/// to, whatever the last search or the last replace did.
#[test]
fn replace_compares_diacritics_unless_told_not_to() {
    let t = "ban bàn bán bạn";
    let mut s = doc_with(t);
    let all = |s: &mut Session, more: serde_json::Value| {
        let mut v = json!({"text": "ban", "with": "x"});
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let n = run(s, "edit.replaceAll", v)["replaced"].clone();
        let after = text(s);
        run(s, "edit.undo", json!({}));
        assert_eq!(text(s), t, "one undo step");
        (n, after)
    };
    assert_eq!(all(&mut s, json!({})), (json!(1), "x bàn bán bạn".into()));
    // Find ignores them, before and after a replace; Replace still doesn't.
    assert_eq!(run(&mut s, "edit.find", json!({"text": "ban"}))["count"], 4);
    assert_eq!(all(&mut s, json!({})).0, 1);
    assert_eq!(all(&mut s, json!({"matchDiacritics": false})), (json!(4), "x x x x".into()));
    assert_eq!(all(&mut s, json!({})).0, 1, "the last replace's choice isn't kept");
    assert_eq!(run(&mut s, "edit.find", json!({"text": "ban"}))["count"], 4, "nor is it Find's");
    // Replace, one match at a time: it steps through the plain word only.
    run(&mut s, "caret.set", json!({"pos": {"block": 0, "off": 0}}));
    let r = run(&mut s, "edit.replace", json!({"text": "ban", "with": "ban"}));
    assert_eq!((&r["replaced"], &r["remaining"]), (&json!(0), &json!(1)));
    assert_eq!(s.find.results.len(), 1, "what is shown is what would be replaced");
}

/// Replace's own `matchDiacritics` never becomes Find's: Find still ignores diacritics afterwards.
#[test]
fn replace_told_to_compare_diacritics_leaves_find_as_it_was() {
    let mut s = doc_with("ban bàn bán bạn");
    run(&mut s, "edit.replaceAll", json!({"text": "ban", "with": "x", "matchDiacritics": true}));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.replace", json!({"text": "ban", "with": "x", "matchDiacritics": true}));
    assert_eq!(run(&mut s, "edit.find", json!({"text": "ban"}))["count"], 4, "Find's own choice");
}

/// Reading Highlight and Find Next show Replace's matches while the search is Replace's.
#[test]
fn a_search_for_replace_shows_what_replace_would_change() {
    let mut s = doc_with("ban bàn bán bạn");
    run(&mut s, "edit.advancedFind", json!({"text": "ban", "highlight": true}));
    assert_eq!(s.find_highlights().len(), 4);
    let r = run(&mut s, "edit.advancedFind", json!({"text": "ban", "forReplace": true}));
    assert_eq!((r["count"].clone(), s.find_highlights().len()), (json!(1), 1));
    assert_eq!(run(&mut s, "edit.findNext", json!({}))["count"], 1, "Find Next goes on with that search");
    let r = run(&mut s, "edit.findNext", json!({"text": "ban", "forReplace": true, "matchDiacritics": false}));
    assert_eq!((r["count"].clone(), s.find_highlights().len()), (json!(4), 4));
    let r = run(&mut s, "edit.find", json!({"text": "ban"}));
    assert_eq!((r["count"].clone(), s.find_highlights().len()), (json!(4), 4));
}

/// Replace All told to ignore diacritics changes exactly the matches Find shows, says how many,
/// and is one undo step.
#[test]
fn replace_all_uses_the_same_matches_and_undoes_in_one_step() {
    let t = format!("Ông Nguyễn Văn Ước và {DECOMPOSED}, Nguyễn Văn Ứng.");
    let mut s = doc_with(&t);
    let n = run(&mut s, "edit.find", json!({"text": "nguyen van uoc"}))["count"].clone();
    assert_eq!(n, 2);
    let r = run(&mut s, "edit.replaceAll", json!({"text": "nguyen van uoc", "with": "Lê Lợi", "matchDiacritics": false}));
    assert_eq!(r["replaced"], n);
    assert_eq!(text(&s), "Ông Lê Lợi và Lê Lợi, Nguyễn Văn Ứng.");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(text(&s), t);
    // `^&` keeps each match's own spelling.
    run(&mut s, "edit.replaceAll", json!({"text": "uoc", "with": "[^&]", "matchDiacritics": false}));
    assert_eq!(text(&s), "Ông Nguyễn Văn [Ước] và Nguye\u{302}\u{303}n Va\u{306}n [U\u{31B}o\u{31B}\u{301}c], Nguyễn Văn Ứng.");
}

/// The longest query allowed still compiles, with or without marks.
#[test]
fn the_longest_query_is_searched() {
    for unit in ["duong ", "đường "] {
        let query: String = unit.repeat(200).chars().take(1024).collect();
        let mut s = doc_with(&unit.repeat(201));
        assert!(run(&mut s, "edit.find", json!({"text": query}))["count"].as_u64().unwrap() >= 1, "{unit}");
    }
}
