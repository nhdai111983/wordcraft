use super::*;
use wordcraft_doc::Document;

/// A letter written elsewhere: Letter paper, 1" margins, Calibri 11, left-aligned, tight lines.
/// Paragraph 0 is a centred bold 14 pt title, 1–2 are body text, 3 is a centred signature line,
/// 4 is empty.
fn letter() -> Session {
    let mut s = Session::new(Document::from_text("CÔNG VĂN\nKính gửi các đơn vị trực thuộc.\nĐề nghị các đơn vị báo cáo trước ngày 15.\nGIÁM ĐỐC\n"));
    s.run("select.all", &json!({"whole": true})).unwrap();
    s.run("layout.size", &json!({"name": "Letter"})).unwrap();
    s.run("layout.margins", &json!({"top": 72.0, "bottom": 72.0, "left": 72.0, "right": 72.0})).unwrap();
    s.run("format.font", &json!({"name": "Calibri"})).unwrap();
    s.run("format.size", &json!({"size": 11.0})).unwrap();
    for i in 0..5 {
        let p = s.doc.para_mut(StoryRef::Body, &Path::top(i)).unwrap();
        p.props.align = Some(Align::Left);
        p.props.line_spacing = Some(LineSpacing::Multiple(0.8));
        p.props.space_after = Some(0.0);
    }
    for i in [0, 3] {
        let p = s.doc.para_mut(StoryRef::Body, &Path::top(i)).unwrap();
        p.props.align = Some(Align::Center);
        let len = p.len();
        p.format(0, len, &|c| {
            c.bold = Some(true);
            c.size = Some(14.0);
        })
        .unwrap();
    }
    s.run("caret.docStart", &json!({})).unwrap();
    s
}

fn para(s: &Session, i: usize) -> (wordcraft_doc::resolve::ResolvedPara, Vec<wordcraft_doc::resolve::ResolvedChar>) {
    let p = s.doc.para(StoryRef::Body, &Path::top(i)).unwrap();
    let chars = p.run_ranges().map(|(_, c)| s.doc.styles.resolve_char(p.props.style.as_deref(), c)).collect();
    (s.doc.styles.resolve_para(&p.props), chars)
}

/// BR-ND30-01: A4 in every section, the decree's margins on each side.
#[test]
fn every_section_gets_a4_and_the_decree_margins() {
    let mut s = letter();
    // A second, landscape section (an appendix table).
    s.doc.para_mut(StoryRef::Body, &Path::top(1)).unwrap().section =
        Some(Box::new(wordcraft_doc::section::SectionProps { landscape: true, ..crate::cmd::page::sect(&s) }));
    s.run(ID, &json!({})).unwrap();
    let a4 = wordcraft_geom::PAPER_SIZES.iter().find(|(n, _, _)| *n == "A4").unwrap();
    let sections = s.doc.sections();
    assert_eq!(sections.len(), 2);
    for (_, x) in sections {
        let (short, long) = (x.page_w.min(x.page_h), x.page_w.max(x.page_h));
        assert!((short - a4.1).abs() < 0.5 && (long - a4.2).abs() < 0.5, "A4: {}×{}", x.page_w, x.page_h);
        assert_eq!(x.landscape, x.page_w > x.page_h, "orientation kept");
        // Left (binding) margin wider than right; top and bottom equal.
        assert!(x.margin_left > x.margin_right && x.margin_left > x.margin_top);
        assert!((x.margin_top - x.margin_bottom).abs() < 0.01);
        assert!((x.margin_left - mm(30.0)).abs() < 0.01 && (x.margin_right - mm(15.0)).abs() < 0.01 && (x.margin_top - mm(20.0)).abs() < 0.01);
    }
}

/// BR-ND30-02/03/04/05: body paragraphs change; the title and signature keep size and alignment.
#[test]
fn body_text_is_reformatted_and_headings_keep_their_look() {
    let mut s = letter();
    s.run(ID, &json!({})).unwrap();
    for i in 0..4 {
        let (_, chars) = para(&s, i);
        assert!(chars.iter().all(|c| c.font == FONT), "paragraph {i} in {FONT}");
    }
    for i in [1, 2] {
        let (rp, chars) = para(&s, i);
        assert!(chars.iter().all(|c| (BODY_MIN..=BODY_MAX).contains(&c.size)), "body size, paragraph {i}");
        assert_eq!(rp.align, Align::Justify, "justified, paragraph {i}");
        assert!(rp.indent_first >= cm(FIRST_LINE_MIN_CM) - 0.5 && rp.indent_first <= cm(FIRST_LINE_CM) + 0.5, "first-line indent, paragraph {i}");
        assert!(matches!(rp.line_spacing, LineSpacing::Multiple(m) if (MIN_LINES..=MAX_LINES).contains(&m)), "line spacing, paragraph {i}");
        assert!(rp.space_after >= MIN_SPACE_AFTER, "space after, paragraph {i}");
    }
    for i in [0, 3] {
        let (rp, chars) = para(&s, i);
        assert_eq!(rp.align, Align::Center, "heading {i} stays centred");
        assert!(chars.iter().all(|c| c.size == 14.0), "heading {i} keeps its size");
        assert_eq!(rp.indent_first, 0.0, "heading {i} gets no indent");
    }
}

/// Body text already 13–14 pt keeps its size; an indent already within the decree's range stays.
#[test]
fn values_already_within_the_decree_stay() {
    let mut s = letter();
    {
        let p = s.doc.para_mut(StoryRef::Body, &Path::top(1)).unwrap();
        let len = p.len();
        p.format(0, len, &|c| c.size = Some(14.0)).unwrap();
        p.props.indent_first = Some(cm(1.0));
    }
    s.run(ID, &json!({})).unwrap();
    let (rp, chars) = para(&s, 1);
    assert!(chars.iter().all(|c| c.size == 14.0));
    assert!((rp.indent_first - cm(1.0)).abs() < 0.01);
}

/// BR-ND30-02: symbol fonts are not replaced.
#[test]
fn symbol_fonts_are_kept() {
    let mut s = letter();
    {
        let p = s.doc.para_mut(StoryRef::Body, &Path::top(1)).unwrap();
        p.format(0, 1, &|c| c.font = Some("Wingdings".into())).unwrap();
    }
    s.run(ID, &json!({})).unwrap();
    let (_, chars) = para(&s, 1);
    assert_eq!(chars.first().map(|c| c.font.as_str()), Some("Wingdings"));
    assert!(chars.iter().skip(1).all(|c| c.font == FONT));
}

/// BR-ND30-06: one undo step brings the document back; the document is marked changed.
#[test]
fn one_undo_restores_the_document() {
    let mut s = letter();
    s.dirty = false;
    let before = s.doc.clone();
    s.run(ID, &json!({})).unwrap();
    assert!(s.dirty, "unsaved changes");
    assert_ne!(s.doc.body, before.body);
    s.run("edit.undo", &json!({})).unwrap();
    assert_eq!(s.doc.body, before.body);
}

/// An empty document, and running twice, are fine; the second run changes nothing.
#[test]
fn empty_document_and_second_run() {
    let mut s = Session::new(Document::from_text(""));
    s.run(ID, &json!({})).unwrap();
    let mut s = letter();
    s.run(ID, &json!({})).unwrap();
    let once = s.doc.body.clone();
    s.run(ID, &json!({})).unwrap();
    assert_eq!(s.doc.body, once);
}

/// BR-ND30-08: a document without page numbers gets them at the top centre from page 2; one
/// that has its own header or numbers keeps them.
#[test]
fn page_numbers_start_on_page_two_only_where_there_were_none() {
    let mut s = letter();
    let r = s.run(ID, &json!({})).unwrap();
    assert_eq!(r["pageNumbers"], json!(true));
    let x = s.doc.sections()[0].1.clone();
    assert!(x.title_page, "no number on the first page");
    let first = x.headers.first.map(|id| s.doc.plain_text(StoryRef::Part(id))).unwrap_or_default();
    assert!(first.trim().is_empty(), "the first page's header is empty");
    let id = x.headers.default.expect("a header with the number");
    let p = s.doc.para(StoryRef::Part(id), &Path::top(0)).unwrap();
    assert_eq!(s.doc.styles.resolve_para(&p.props).align, Align::Center);
    assert!(p.objects.iter().any(|o| matches!(o, InlineObject::Field { instr, .. } if instr == "PAGE")));
    // Running again adds nothing more.
    let parts = s.doc.parts.len();
    assert_eq!(s.run(ID, &json!({})).unwrap()["pageNumbers"], json!(false));
    assert_eq!(s.doc.parts.len(), parts);

    let mut s = letter();
    s.run("insert.pageNumber", &json!({"position": "bottom"})).unwrap();
    let before = s.doc.sections()[0].1.headers;
    assert_eq!(s.run(ID, &json!({})).unwrap()["pageNumbers"], json!(false), "numbers in the footer stay");
    assert_eq!(s.doc.sections()[0].1.headers, before);
}
