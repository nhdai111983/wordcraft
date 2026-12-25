//! NexusOffice: where Insert puts what it adds while text is selected, and hiding objects from
//! the Selection Pane.
//!
//! Text Box, Drawing Canvas, Signature Line, Footnote and Endnote deleted the selected text and
//! took its place. Word keeps it: a note's mark, a canvas and a signature line go after the
//! selected text, and a text box takes the text in.

use crate::{CmdError, Session};
use wordcraft_doc::edit::Fragment;
use wordcraft_doc::{Block, Pos, StoryRef};

/// Where something goes after the selected text, which stays; the caret without a selection.
pub(crate) fn after_selection(s: &mut Session) -> Result<Pos, CmdError> {
    if super::canvas::selected_member(s).is_some() {
        return Err(CmdError::Disabled("a shape inside a drawing canvas is selected".into()));
    }
    let (_, end) = s.sel.ordered();
    s.sel = crate::Selection::caret(end.clone());
    Ok(end)
}

/// The selected paragraphs of body text a new text box takes in, removed from the page. None when
/// nothing is selected, or something a box can't hold as text: a table, a picture, a note's mark.
pub(crate) fn text_for_box(s: &mut Session) -> Result<Option<Fragment>, CmdError> {
    let (a, b) = s.sel.ordered();
    if a == b || a.story != StoryRef::Body || a.path.parent() != b.path.parent() {
        return Ok(None);
    }
    let taken = s.doc.copy_range(&a, &b);
    if !taken.blocks.iter().all(|b| matches!(b, Block::Para(p) if p.objects.is_empty())) {
        return Ok(None);
    }
    super::delete_selection(s)?;
    Ok(Some(taken))
}

/// `arrange.hide`: hides (or shows) the object `index` of `arrange.selectionPane`'s list, or all.
pub(crate) fn hide(s: &mut Session, v: &serde_json::Value) -> crate::CmdResult {
    let hidden = crate::p::bool(v, "value").unwrap_or(true);
    let only = crate::p::u64(v, "index").map(|i| i as usize);
    let targets: Vec<Pos> =
        super::objects::all_objects(s).into_iter().enumerate().filter(|(i, _)| only.is_none_or(|o| o == *i)).map(|(_, (pos, _))| pos).collect();
    if targets.is_empty() {
        return Err(CmdError::Params("no such object".into()));
    }
    for pos in targets {
        if let Some(float) = s.doc.para_mut(pos.story, &pos.path)?.object_at_mut(pos.off).and_then(|o| o.float_mut()) {
            float.hidden = hidden;
        }
    }
    Ok(serde_json::json!({"hidden": hidden}))
}

#[cfg(test)]
mod tests {
    use crate::Session;
    use serde_json::json;

    fn selected(text: &str) -> Session {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("text.insert", &json!({"text": text})).unwrap();
        s.run("select.all", &json!({})).unwrap();
        s
    }

    #[test]
    fn what_insert_adds_never_deletes_the_selected_text() {
        for id in ["references.footnote", "references.endnote", "insert.canvas", "insert.signatureLine", "references.bibliography", "insert.table"] {
            let mut s = selected("Điều khoản thanh toán");
            s.run(id, &json!({})).unwrap();
            assert!(s.doc.plain_text(wordcraft_doc::StoryRef::Body).starts_with("Điều khoản thanh toán"), "{id}");
        }
    }

    #[test]
    fn a_table_of_contents_goes_above_the_selected_heading() {
        let mut s = selected("Điều khoản thanh toán");
        s.run("styles.apply", &json!({"style": "Heading 1"})).unwrap();
        s.run("select.all", &json!({})).unwrap();
        s.run("references.toc", &json!({})).unwrap();
        let text = s.doc.plain_text(wordcraft_doc::StoryRef::Body);
        assert!(text.trim_end().ends_with("Điều khoản thanh toán"), "{text}");
        assert!(text.matches("Điều khoản thanh toán").count() >= 2, "the heading is listed: {text}");
    }

    #[test]
    fn a_text_box_takes_the_selected_text_in() {
        let mut s = selected("Điều khoản thanh toán");
        let story = s.run("insert.textBox", &json!({})).unwrap()["story"].as_u64().unwrap() as u32;
        assert_eq!(s.doc.plain_text(wordcraft_doc::StoryRef::Part(story)).trim(), "Điều khoản thanh toán");
        assert!(!s.doc.plain_text(wordcraft_doc::StoryRef::Body).contains("Điều"));
        s.run("edit.undo", &json!({})).unwrap();
        assert!(s.doc.plain_text(wordcraft_doc::StoryRef::Body).contains("Điều"));
    }

    #[test]
    fn an_object_hides_and_shows_again_by_its_place_in_the_list() {
        let mut s = Session::new(wordcraft_doc::Document::new());
        s.run("insert.textBox", &json!({"text": "một"})).unwrap();
        let hidden = |s: &mut Session| s.run("arrange.selectionPane", &json!({})).unwrap()[0]["hidden"].as_bool().unwrap();
        assert!(!hidden(&mut s));
        s.run("arrange.hide", &json!({"index": 0})).unwrap();
        assert!(hidden(&mut s));
        s.run("arrange.hide", &json!({"value": false})).unwrap();
        assert!(!hidden(&mut s));
        assert!(s.run("arrange.hide", &json!({"index": 9})).is_err());
    }
}
