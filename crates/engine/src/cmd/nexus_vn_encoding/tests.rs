use super::*;
use wordcraft_doc::Document;

/// A document typed in the old fonts: a TCVN3 heading in the capitals font, a TCVN3 line, a VNI
/// line, and a line in Unicode that must not change.
fn old_document() -> Session {
    let mut s = Session::new(Document::from_text(
        "céng hoµ x· héi chñ nghÜa viÖt nam\nQuyÕt \u{00AE}\u{00DE}nh vÒ viÖc giao nhiÖm vô\nTieáng Vieät coù daáu\nTiếng Việt Unicode giữ nguyên\n",
    ));
    for i in 0..4 {
        let p = s.doc.para_mut(StoryRef::Body, &Path::top(i)).unwrap();
        let len = p.len();
        p.format(0, len, &move |c| c.font = Some(name_of(i))).unwrap();
        p.mark.font = Some(name_of(i));
    }
    // Part of line 1 is bold, so a run boundary falls inside the converted text.
    let p = s.doc.para_mut(StoryRef::Body, &Path::top(1)).unwrap();
    p.format(0, 6, &|c| c.bold = Some(true)).unwrap();
    s
}

fn name_of(i: usize) -> String {
    [".VnTimeH", ".VnTime", "VNI-Times", "Times New Roman"].get(i).unwrap_or(&"Times New Roman").to_string()
}

fn text(s: &Session, i: usize) -> String {
    s.doc.para(StoryRef::Body, &Path::top(i)).map(|p| p.text.clone()).unwrap_or_default()
}

fn fonts(s: &Session, i: usize) -> Vec<String> {
    let p = s.doc.para(StoryRef::Body, &Path::top(i)).unwrap();
    p.run_ranges().map(|(_, c)| s.doc.styles.resolve_char(p.props.style.as_deref(), c).font).collect()
}

/// BR-VNENC-01/02: every run in a TCVN3 or VNI font reads as Vietnamese in a Unicode font, the
/// capitals font comes out in capitals, bold stays where it was, and Unicode text is untouched.
#[test]
fn legacy_fonts_become_unicode_text_in_unicode_fonts() {
    let mut s = old_document();
    let unicode_before = text(&s, 3);
    let out = s.run(ID, &json!({})).unwrap();
    assert_eq!(text(&s, 0), "CỘNG HOÀ XÃ HỘI CHỦ NGHĨA VIỆT NAM");
    assert_eq!(text(&s, 1), "Quyết định về việc giao nhiệm vụ");
    assert_eq!(text(&s, 2), "Tiếng Việt có dấu");
    assert_eq!(text(&s, 3), unicode_before, "Unicode text is left alone");
    for i in 0..3 {
        assert!(fonts(&s, i).iter().all(|f| f == "Times New Roman"), "line {i}: {:?}", fonts(&s, i));
    }
    let p = s.doc.para(StoryRef::Body, &Path::top(1)).unwrap();
    let bold: String = p.run_ranges().filter(|(_, c)| c.bold == Some(true)).filter_map(|(r, _)| p.text.get(r)).collect();
    assert_eq!(bold, "Quyết", "the bold word is still bold after its length changed");
    assert!(out["runs"].as_u64().is_some_and(|n| n >= 3), "{out}");
    assert_eq!(out["fonts"][".VnTime"], "Times New Roman");
    // One undo step brings the old text back.
    s.run("edit.undo", &json!({})).unwrap();
    assert_eq!(text(&s, 2), "Tieáng Vieät coù daáu");
    assert_eq!(text(&s, 0), "céng hoµ x· héi chñ nghÜa viÖt nam");
}

/// BR-VNENC-03: a style in a legacy font gets the Unicode font, so text typed later isn't in it;
/// running again finds nothing more to do.
#[test]
fn styles_get_the_unicode_font_and_a_second_run_changes_nothing() {
    let mut s = old_document();
    if let Some(normal) = std::sync::Arc::make_mut(&mut s.doc.styles).get_mut("Normal") {
        normal.chr.font = Some(".VnTime".into());
    }
    let out = s.run(ID, &json!({})).unwrap();
    assert!(out["styles"].as_u64().is_some_and(|n| n >= 1), "{out}");
    assert_eq!(s.doc.styles.styles.iter().find(|st| st.id == "Normal").and_then(|st| st.chr.font.clone()).as_deref(), Some("Times New Roman"));
    let again = s.run(ID, &json!({})).unwrap();
    assert_eq!(again["runs"], 0, "{again}");
    assert_eq!(again["styles"], 0);
}

/// BR-VNENC-04: with the encoding given, the selection is converted whatever its font, and stays
/// selected; nothing selected is refused rather than converting the whole document blind.
#[test]
fn a_given_encoding_converts_the_selection() {
    let mut s = Session::new(Document::from_text("Mét sè ch\u{00F7} TCVN3 trong ph\u{00AB}ng th\u{00AD}êng\n"));
    s.run("select.all", &json!({})).unwrap();
    s.run(ID, &json!({"from": "tcvn3"})).unwrap();
    assert_eq!(text(&s, 0), "Một số chữ TCVN3 trong phông thường");
    // Selecting within the paragraph: the selection still ends after the converted text.
    let len = s.doc.para(StoryRef::Body, &Path::top(0)).map_or(0, |p| p.len());
    let start = Pos { story: StoryRef::Body, path: Path::top(0), off: 0 };
    s.sel.anchor = start.clone();
    s.sel.focus = Pos { off: len, ..start.clone() };
    let p = s.doc.para_mut(StoryRef::Body, &Path::top(0)).unwrap();
    p.delete(0, len).unwrap();
    p.insert_text(0, "Tieáng Vieät", &CharProps::default()).unwrap();
    let typed = s.doc.para(StoryRef::Body, &Path::top(0)).map_or(0, |p| p.len());
    s.sel.focus = Pos { off: typed, ..start };
    s.run(ID, &json!({"from": "vni"})).unwrap();
    assert_eq!(text(&s, 0), "Tiếng Việt");
    let (a, b) = s.sel.ordered();
    assert_eq!((a.off, b.off), (0, text(&s, 0).len()), "the selection still covers the converted text");
    s.run("caret.docStart", &json!({})).unwrap();
    assert!(s.run(ID, &json!({"from": "vni"})).is_err());
    assert!(s.run(ID, &json!({"from": "big5"})).is_err());
}

/// Objects inside a legacy-font run (a note reference, a field) are kept where they were: only
/// the text around them is converted.
#[test]
fn objects_in_a_legacy_run_survive_the_conversion() {
    use wordcraft_doc::para::{InlineObject, NoteKind};
    let mut s = Session::new(Document::from_text("ViÖt Nam\n"));
    let note = s.doc.add_part(
        wordcraft_doc::PartKind::Footnote,
        vec![wordcraft_doc::para_block(wordcraft_doc::Paragraph::with_text("Ghi chó", CharProps::default()))],
    );
    let noteref = InlineObject::NoteRef { kind: NoteKind::Footnote, id: note, custom: String::new() };
    s.doc.insert_object(&Pos::body(0, "ViÖt".len()), noteref, &CharProps::default()).unwrap();
    let field = InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() };
    s.doc.insert_object(&Pos::body(0, 0), field, &CharProps::default()).unwrap();
    let p = s.doc.para_mut(StoryRef::Body, &Path::top(0)).unwrap();
    let len = p.len();
    p.format(0, len, &|c| c.font = Some(".VnTime".into())).unwrap();
    let objects_before = s.doc.para(StoryRef::Body, &Path::top(0)).map_or(0, |p| p.objects.len());
    s.run(ID, &json!({})).unwrap();
    let p = s.doc.para(StoryRef::Body, &Path::top(0)).unwrap();
    assert_eq!(p.objects.len(), objects_before, "pictures, notes and fields aren't dropped");
    assert_eq!(p.text.replace(OBJ, ""), "Việt Nam");
    assert!(p.text.starts_with(OBJ) && p.text.contains(&format!("Việt{OBJ}")), "each object stays where it was: {:?}", p.text);
    assert!(fonts(&s, 0).iter().all(|f| f == "Times New Roman"), "{:?}", fonts(&s, 0));
}

/// Unicode typed into a paragraph that still has an old font (Unikey over `.VnTime` or
/// `VNI-Times`) is left as it is and counted as skipped, rather than read as TCVN3 or VNI and
/// garbled (`có` would become `cú`).
#[test]
fn unicode_text_in_an_old_font_is_kept() {
    let mut s = Session::new(Document::from_text("Tiếng Việt có dấu\nTiếng Việt có dấu\n"));
    for (i, font) in [".VnTime", "VNI-Times"].into_iter().enumerate() {
        let p = s.doc.para_mut(StoryRef::Body, &Path::top(i)).unwrap();
        let len = p.len();
        p.format(0, len, &move |c| c.font = Some(font.into())).unwrap();
    }
    assert!(!has_legacy_text(&s.doc), "nothing to offer");
    let r = s.run(ID, &json!({})).unwrap();
    assert_eq!(r["skipped"], json!(2), "{r}");
    for i in 0..2 {
        assert_eq!(text(&s, i), "Tiếng Việt có dấu");
    }
}

/// Short words typed in Unicode over an old font are kept, a word that could be either follows
/// them, and old text in the same document is still converted.
#[test]
fn short_unicode_paragraphs_are_kept() {
    let words = ["Có", "Không", "Tên", "Giá", "mét"];
    let mut s = Session::new(Document::from_text(&format!("{}\nS\u{00E8} l\u{00AD}\u{00EE}ng\n", words.join("\n"))));
    for i in 0..=words.len() {
        let p = s.doc.para_mut(StoryRef::Body, &Path::top(i)).unwrap();
        let len = p.len();
        p.format(0, len, &|c| c.font = Some(".VnTime".into())).unwrap();
    }
    s.run(ID, &json!({})).unwrap();
    for (i, word) in words.iter().enumerate() {
        assert_eq!(text(&s, i), *word);
    }
    assert_eq!(text(&s, words.len()), "Số lượng");
}
