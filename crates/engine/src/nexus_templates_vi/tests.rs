use serde_json::json;
use wordcraft_doc::{Block, Document, StoryRef};

use crate::Session;

fn ids(s: &mut Session) -> Vec<String> {
    let v = s.run(crate::cmd::nexus_templates::ID, &json!({})).unwrap();
    v["templates"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap().to_string()).collect()
}

/// Every listed template opens as a new document on A4 in Vietnamese, with the decree's wide
/// left margin, even on a computer whose region isn't Vietnam, and leaves nothing to undo.
#[test]
fn every_template_opens_on_a4_in_vietnamese() {
    let mut s = Session::new(Document::new());
    let all = ids(&mut s);
    assert!(all.len() >= 11, "{all:?}");
    for id in &all {
        s.run("file.new", &json!({"template": id})).unwrap();
        let d = &s.doc;
        assert!((d.last_section.page_w - 595.28).abs() < 0.5, "{id}: A4");
        assert!(d.last_section.margin_left > d.last_section.margin_right, "{id}: binding margin on the left");
        assert_eq!(d.styles.default_chr.lang.as_deref(), Some("vi-VN"), "{id}");
        assert!(!s.can_undo(), "{id}: a template is a fresh document");
        let text = d.plain_text(StoryRef::Body);
        assert!(text.contains('['), "{id}: places to fill in: {text}");
        let l = wordcraft_layout::layout(d, &mut wordcraft_layout::LayoutCache::new(), &Default::default());
        assert!(!l.pages.is_empty(), "{id}");
    }
}

/// The administrative documents carry the national motto beside the issuing body, and that head
/// and the signature block survive a save to .docx and back.
#[test]
fn the_motto_and_signature_survive_docx() {
    let dir = std::env::temp_dir().join(format!("wc-tpl-vi-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for id in ["vi.congvan", "vi.quyetdinh", "vi.donnghiphep"] {
        let mut s = Session::new(Document::new());
        s.run("file.new", &json!({"template": id})).unwrap();
        let path = dir.join(format!("{id}.docx"));
        s.run("file.saveAs", &json!({"path": path.to_string_lossy()})).unwrap();
        let mut back = Session::new(Document::new());
        back.run("file.open", &json!({"path": path.to_string_lossy()})).unwrap();
        let text = back.doc.plain_text(StoryRef::Body);
        assert!(text.contains("CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM") && text.contains("Độc lập - Tự do - Hạnh phúc"), "{id}: {text}");
        let tables = back.doc.body.iter().filter(|b| matches!(&***b, Block::Table(_))).count();
        assert!(tables >= 1, "{id}: the head or signature table");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_unknown_name_is_no_template() {
    assert!(super::template("vi.nope").is_none());
    assert!(super::template("letter").is_none(), "upstream's names stay upstream's");
}
