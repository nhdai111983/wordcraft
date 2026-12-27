//! NexusOffice: text the editor writes into a Vietnamese document (QC 2026-10-26).
//!
//! A few commands put words of their own into the document: a content control's placeholder
//! ("Type here."), a bibliography's heading ("References"), a table of contents' or an index's
//! heading. That is document text, not interface text, so it follows the language of the text at
//! the caret (else the document's), not the interface catalog: a Vietnamese document gets
//! Vietnamese words whatever language the window speaks, and every other language keeps
//! upstream's English (QC-DOC-04). The wording is our own.

/// Is `lang` (a BCP 47 tag such as `vi-VN`, `vi`, `vi_VN`) Vietnamese?
pub fn is_vi(lang: Option<&str>) -> bool {
    lang.is_some_and(|l| l.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("vi")) && matches!(l.as_bytes().get(2), None | Some(b'-' | b'_')))
}

/// The language to treat text marked `tag` as: Vietnamese when the document reads as Vietnamese
/// though it is marked English (or not at all), as documents from an English Word are. Dates,
/// captions, sorting and the numbers in a table's formulas follow it; the document keeps its tag.
pub fn text_lang(doc: &wordcraft_doc::Document, tag: Option<String>) -> Option<String> {
    let english = tag.as_deref().is_some_and(|t| wordcraft_proof::ProofLang::from_tag(Some(t)).is_english());
    if english && document_reads_vietnamese(doc) { Some("vi-VN".into()) } else { tag }
}

/// [`text_lang`] of a paragraph's own language: what "18.000.000" in a table's cell is read by.
pub fn para_text_lang(doc: &wordcraft_doc::Document, p: &wordcraft_doc::Paragraph) -> Option<String> {
    text_lang(doc, crate::cmd::para_lang(doc, p))
}

/// The `lang` a sort dialog adds to its command: Vietnamese when the document reads as Vietnamese
/// though its text is marked English, else none (each text's own language decides).
pub fn sort_lang(doc: &wordcraft_doc::Document) -> Option<String> {
    let marked = || Some("en-US".to_string());
    text_lang(doc, marked()).filter(|l| is_vi(Some(l)))
}

/// Whether most of a document's first written paragraphs read as Vietnamese. The answer is kept
/// for the last few documents by those paragraphs' revisions, as a sort asks once a row.
fn document_reads_vietnamese(doc: &wordcraft_doc::Document) -> bool {
    use std::cell::RefCell;
    thread_local!(static SEEN: RefCell<Vec<(Vec<u64>, bool)>> = const { RefCell::new(Vec::new()) });
    fn first_paragraphs<'a>(blocks: &'a [std::sync::Arc<wordcraft_doc::Block>], out: &mut Vec<&'a wordcraft_doc::Paragraph>) {
        for block in blocks {
            if out.len() >= 24 {
                return;
            }
            match &**block {
                wordcraft_doc::Block::Para(p) if p.text.chars().any(char::is_alphabetic) => out.push(p),
                wordcraft_doc::Block::Table(t) => {
                    for cell in t.rows.iter().take(3).flat_map(|r| &r.cells) {
                        first_paragraphs(&cell.blocks, out);
                    }
                }
                _ => {}
            }
        }
    }
    let mut paras = Vec::new();
    first_paragraphs(&doc.body, &mut paras);
    let key: Vec<u64> = paras.iter().map(|p| p.rev).collect();
    if let Some(known) = SEEN.with_borrow(|s| s.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)) {
        return known;
    }
    let reading = paras.iter().filter(|p| wordcraft_layout::reads_vietnamese(&p.text)).count();
    let answer = reading > 0 && reading * 2 >= paras.len();
    SEEN.with_borrow_mut(|s| {
        s.truncate(3);
        s.insert(0, (key, answer));
    });
    answer
}

/// English text the editor writes into documents, and its Vietnamese.
const VI: &[(&str, &str)] = &[
    ("Type here.", "Nhập nội dung."),
    ("Chapter %1", "Chương %1"),
    ("[Type here]", "[Nhập nội dung]"),
    ("[Document title]", "[Tiêu đề tài liệu]"),
    ("Pick an option.", "Chọn một mục."),
    ("Pick a date.", "Chọn ngày."),
    ("References", "Tài liệu tham khảo"),
    ("Works Cited", "Tài liệu trích dẫn"),
    ("Bibliography", "Thư mục tài liệu"),
    ("Contents", "Mục lục"),
    ("Index", "Chỉ mục"),
    ("Your text here", "Nhập chữ của bạn"),
    ("Table of Authorities", "Danh mục căn cứ"),
    ("Figure", "Hình"),
    ("Table", "Bảng"),
    ("Equation", "Phương trình"),
    ("Document Title", "Tiêu đề văn bản"),
    ("Document subtitle", "Phụ đề"),
    ("DRAFT", "BẢN NHÁP"),
    ("CONFIDENTIAL", "TÀI LIỆU MẬT"),
    ("DO NOT COPY", "KHÔNG SAO CHÉP"),
    ("SAMPLE", "BẢN MẪU"),
    ("ASAP", "GẤP"),
    ("URGENT", "KHẨN"),
    ("Series 1", "Chuỗi 1"),
    ("Series 2", "Chuỗi 2"),
    ("Series 3", "Chuỗi 3"),
    // Insert › Table › Quick Tables.
    ("Item", "Mặt hàng"),
    ("Needed", "Cần mua"),
    ("Books", "Sách"),
    ("Magazines", "Tạp chí"),
    ("Notebooks", "Vở"),
    ("Paper pads", "Tập giấy"),
    ("Pens", "Bút bi"),
    ("Pencils", "Bút chì"),
    ("Column A", "Cột A"),
    ("Column B", "Cột B"),
    ("Column C", "Cột C"),
    ("Row 1", "Hàng 1"),
    ("Row 2", "Hàng 2"),
    ("Row 3", "Hàng 3"),
];

/// `en` as written into text in `lang`: its Vietnamese for Vietnamese text, else `en` itself.
pub fn doc_text<'a>(lang: Option<&str>, en: &'a str) -> &'a str {
    if !is_vi(lang) {
        return en;
    }
    VI.iter().find(|(e, _)| *e == en).map_or(en, |(_, v)| v)
}

/// A formula's result under Vietnamese amounts written with thousands points ("18.000.000") is
/// written with them too; otherwise `text` as it is.
pub fn grouped_like_table(t: &wordcraft_doc::Table, text: String, lang: Option<&str>) -> String {
    let grouped = |s: &str| {
        let mut parts = s.trim().split('.');
        let first = parts.next().unwrap_or_default().trim_start_matches('-');
        let rest: Vec<&str> = parts.collect();
        let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
        !rest.is_empty() && first.len() <= 3 && digits(first) && rest.iter().all(|p| p.len() == 3 && digits(p))
    };
    if !is_vi(lang) || !t.rows.iter().flat_map(|r| &r.cells).any(|c| grouped(&crate::cmd::table::cell_text(c))) {
        return text;
    }
    let (sign, number) = text.strip_prefix('-').map_or(("", text.as_str()), |n| ("-", n));
    let (whole, decimals) = number.split_once(',').map_or((number, None), |(w, d)| (w, Some(d)));
    if !whole.bytes().all(|b| b.is_ascii_digit()) {
        return text;
    }
    let mut out = String::from(sign);
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(digit);
    }
    if let Some(d) = decimals {
        out.push(',');
        out.push_str(d);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;
    use serde_json::json;
    use wordcraft_doc::StoryRef;

    #[test]
    fn a_vietnamese_price_table_marked_english_adds_up() {
        let mut s = crate::Session::new(wordcraft_doc::Document::new());
        s.run("text.insert", &serde_json::json!({"text": "Bảng báo giá máy tính\nKính gửi: Công ty Bình Minh\n"})).unwrap();
        s.run("insert.table", &serde_json::json!({"rows": 3, "cols": 1})).unwrap();
        for value in ["18.000.000", "2.500.000"] {
            s.run("text.insert", &serde_json::json!({"text": value})).unwrap();
            s.run("text.tab", &serde_json::json!({})).unwrap();
        }
        let r = s.run("table.formula", &serde_json::json!({"formula": "=SUM(ABOVE)"})).unwrap();
        assert_eq!(r["result"].as_str(), Some("20.500.000"));
    }

    #[test]
    fn a_vietnamese_document_marked_english_is_treated_as_vietnamese() {
        let doc = |lines: &str| {
            let mut s = crate::Session::new(wordcraft_doc::Document::new());
            s.run("text.insert", &serde_json::json!({"text": lines})).unwrap();
            s.doc
        };
        let tag = || Some("en-US".to_string());
        let vi = doc("Bảng báo giá\nNgày báo giá: 15 tháng 10\nKính gửi: Công ty Bình Minh");
        assert_eq!(super::text_lang(&vi, tag()).as_deref(), Some("vi-VN"));
        assert_eq!(super::text_lang(&vi, Some("fr-FR".into())).as_deref(), Some("fr-FR"), "only English gives way");
        let en = doc("Quarterly report\nThe office in Hà Nội opened in May\nSales grew");
        assert_eq!(super::text_lang(&en, tag()).as_deref(), Some("en-US"));
    }

    #[test]
    fn vietnamese_text_gets_vietnamese_words() {
        assert!(is_vi(Some("vi-VN")) && is_vi(Some("vi")) && is_vi(Some("VI_vn")));
        assert!(!is_vi(Some("vie")) && !is_vi(Some("en-US")) && !is_vi(None) && !is_vi(Some("v")));
        assert_eq!(doc_text(Some("vi-VN"), "Pick a date."), "Chọn ngày.");
        assert_eq!(doc_text(Some("en-US"), "Pick a date."), "Pick a date.");
        assert_eq!(doc_text(Some("vi-VN"), "Something else"), "Something else");
    }

    /// Captions, cover pages, watermarks, charts and quick tables in a Vietnamese document start
    /// in Vietnamese, and a cross-reference still finds the captions.
    #[test]
    fn inserted_samples_in_a_vietnamese_document() {
        let mut s = vi_session();
        s.run("references.caption", &json!({"label": "Figure", "text": "Sơ đồ"})).unwrap();
        assert!(s.doc.plain_text(StoryRef::Body).contains("Hình "), "{}", s.doc.plain_text(StoryRef::Body));
        let targets = s.run("insert.crossReference", &json!({"to": "figure", "target": "Hình 1", "show": "text"}));
        assert!(targets.is_ok(), "{targets:?}");
        s.run("design.watermark", &json!({})).unwrap();
        assert_eq!(s.doc.settings.watermark.as_ref().map(|w| w.text.as_str()), Some("BẢN NHÁP"));
        let mut s = vi_session();
        s.run("table.quick", &json!({})).unwrap();
        s.run("insert.coverPage", &json!({})).unwrap();
        let text = s.doc.plain_text(StoryRef::Body);
        assert!(text.contains("Tiêu đề văn bản") && text.contains("Mặt hàng") && !text.contains("Needed"), "{text}");
    }

    fn vi_session() -> Session {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("review.language", &json!({"lang": "vi-VN", "default": true})).unwrap();
        s
    }

    /// QC-DOC-04: Developer › content controls and References › Bibliography in a Vietnamese
    /// document write Vietnamese; an English document is unchanged.
    #[test]
    fn controls_and_headings_in_a_vietnamese_document() {
        for (cmd, vi, en) in [
            ("developer.plainText", "Nhập nội dung.", "Type here."),
            ("developer.richText", "Nhập nội dung.", "Type here."),
            ("developer.datePicker", "Chọn ngày.", "Pick a date."),
            ("developer.dropDown", "Chọn một mục.", "Pick an option."),
            ("developer.comboBox", "Chọn một mục.", "Pick an option."),
        ] {
            let mut s = vi_session();
            s.run(cmd, &json!({})).unwrap();
            assert_eq!(s.doc.plain_text(StoryRef::Body), vi, "{cmd}");
            let mut e = Session::new(wordcraft_doc::Document::new());
            e.run(cmd, &json!({})).unwrap();
            assert_eq!(e.doc.plain_text(StoryRef::Body), en, "{cmd}");
        }
        let mut s = vi_session();
        s.run("references.bibliography", &json!({})).unwrap();
        assert!(s.doc.plain_text(StoryRef::Body).starts_with("Tài liệu tham khảo"), "{}", s.doc.plain_text(StoryRef::Body));
        assert!(!s.doc.plain_text(StoryRef::Body).contains("References"));
        // A title the caller gives is kept.
        let mut s = vi_session();
        s.run("references.bibliography", &json!({"title": "Nguồn"})).unwrap();
        assert!(s.doc.plain_text(StoryRef::Body).starts_with("Nguồn"));
    }

    /// Test tay 02/11: Insert > WordArt in a Vietnamese document started with "Your text here".
    #[test]
    fn wordart_placeholder_in_a_vietnamese_document() {
        let story = |s: &mut Session, params: serde_json::Value| -> String {
            let r = s.run("insert.wordArt", &params).unwrap();
            let id = r["story"].as_u64().unwrap() as u32;
            s.doc.plain_text(StoryRef::Part(id))
        };
        let mut s = vi_session();
        assert_eq!(story(&mut s, json!({})), "Nhập chữ của bạn");
        // Blank text falls back to the same placeholder; the caller's text is kept.
        let mut s = vi_session();
        assert_eq!(story(&mut s, json!({"text": "   "})), "Nhập chữ của bạn");
        let mut s = vi_session();
        assert_eq!(story(&mut s, json!({"text": "Chữ nghệ thuật"})), "Chữ nghệ thuật");
        let mut e = Session::new(wordcraft_doc::Document::new());
        assert_eq!(story(&mut e, json!({})), "Your text here");
    }

    /// Henry, 03/11: Enter in WordArt "doesn't make a new line". It did, but the box kept the
    /// height of one line and hid the rest. A new WordArt box resizes to fit its text, as Word's
    /// does (`a:spAutoFit`), so every line shows; long text that wraps too.
    #[test]
    fn wordart_shows_every_line() {
        use wordcraft_layout::display::Draw;
        // The text page 1 draws as glyphs, and how many WordArt outlines it draws (a gradient
        // WordArt's letters are outlines): a line the box hides draws neither.
        let drawn = |s: &mut Session| -> (String, usize) {
            let layout = s.layout();
            let draws = wordcraft_layout::display::page_display(&s.doc, &layout.pages[0], &Default::default());
            let text = draws
                .iter()
                .filter_map(|d| match d {
                    Draw::Glyphs { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(" ");
            (text, draws.iter().filter(|d| matches!(d, Draw::Art { .. })).count())
        };
        for style in ["solid", "gradient"] {
            let mut s = vi_session();
            let r = s.run("insert.wordArt", &json!({"style": style, "text": "Dòng một"})).unwrap();
            let id = r["story"].as_u64().unwrap() as u32;
            assert!(s.doc.parts.get(&id).is_some_and(|p| p.body.auto_fit), "a new WordArt box resizes to fit its text");
            // The caret at the end of the WordArt's text, as after typing it (36 pt).
            let end = s.doc.end_of(StoryRef::Part(id));
            s.sel = crate::Selection { anchor: end.clone(), focus: end };
            let (text_one, art_one) = drawn(&mut s);
            s.run("text.newParagraph", &json!({})).unwrap();
            s.run("text.insert", &json!({"text": "Dòng hai"})).unwrap();
            assert_eq!(s.doc.plain_text(StoryRef::Part(id)), "Dòng một\nDòng hai");
            let (text_two, art_two) = drawn(&mut s);
            assert!(
                text_two.contains("Dòng hai") || art_two > art_one,
                "{style}: the second line is drawn too: {text_one:?}/{art_one} → {text_two:?}/{art_two}"
            );
        }
        // A bent WordArt keeps the height its shape gives it.
        let mut s = vi_session();
        let r = s.run("insert.wordArt", &json!({"transform": "textArchUp"})).unwrap();
        let id = r["story"].as_u64().unwrap() as u32;
        assert!(s.doc.parts.get(&id).is_some_and(|p| !p.body.auto_fit));
    }
}
