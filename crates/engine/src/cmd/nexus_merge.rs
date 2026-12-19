//! NexusOffice (W1.2): merge documents: each file is added at the end of the open document, in
//! the order given, as Insert › Text from File brings one in (its pictures, lists and styles come
//! along), each starting on a new page unless `pageBreak` is false. One undo step.

use serde_json::{Value, json};
use wordcraft_doc::{Block, StoryRef};

use super::split_para;
use crate::{CmdError, CmdResult, CommandSpec, Selection, Session};

pub const ID: &str = "file.mergeDocuments";

/// The most files one merge brings in.
const MAX_FILES: usize = 100;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new(ID, "Merge Documents", "File › Open", merge)
            .params(r#"{"paths": [string], "pageBreak"?: bool (default true)} → {"added": n}: adds each document (.docx, .doc, .odt, .rtf…) at the end of the open one, in order, with its pictures, lists and styles, each starting on a new page unless pageBreak is false. One undo step"#),
    ]
}

fn merge(s: &mut Session, v: &Value) -> CmdResult {
    let paths: Vec<&str> = v.get("paths").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    if paths.is_empty() {
        return Err(CmdError::Params(format!("{ID}: missing `paths`")));
    }
    if paths.len() > MAX_FILES {
        return Err(CmdError::Params(format!("{ID}: at most {MAX_FILES} files at once")));
    }
    let page_break = v.get("pageBreak").and_then(Value::as_bool).unwrap_or(true);
    // Every file is read before anything changes, so a bad one leaves the document as it was.
    let mut docs = Vec::with_capacity(paths.len());
    for path in &paths {
        let d = crate::io::open_path(std::path::Path::new(path)).map_err(|e| CmdError::Failed(format!("{path}: {e}")))?;
        docs.push(d);
    }
    let mut at = s.doc.end_of(StoryRef::Body);
    let empty = s.doc.plain_text(StoryRef::Body).trim().is_empty();
    for (i, d) in docs.into_iter().enumerate() {
        // A new paragraph after what is there; the first file into an empty document goes in
        // the empty paragraph.
        let fresh = !(i == 0 && empty);
        if fresh {
            at = split_para(s, &at)?;
        }
        let mut frag = s.doc.adopt(d);
        super::paste::unlink_sections(&mut frag.blocks);
        // The file's first paragraph keeps its own look (a heading stays a heading), and starts
        // the new page: inserting into a paragraph would keep that paragraph's look instead.
        let first = frag.blocks.first().and_then(|b| if let Block::Para(p) = b { Some(p.props.clone()) } else { None });
        let start = at.clone();
        at = s.doc.insert_fragment(&at, &frag)?;
        if let Some(mut props) = first {
            if fresh && page_break {
                props.page_break_before = Some(true);
            }
            s.doc.para_mut(start.story, &start.path)?.props = props;
        } else if fresh && page_break {
            // A file that starts with a table: the break goes on the paragraph before it.
            s.doc.para_mut(start.story, &start.path)?.props.page_break_before = Some(true);
        }
    }
    s.sel = Selection::caret(at);
    Ok(json!({ "added": paths.len() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("wc-merge-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn body(s: &Session) -> String {
        s.doc.plain_text(StoryRef::Body)
    }

    /// Two files join the open document after its text, in order, each on a new page with its
    /// heading still a heading; one undo takes it all back; a missing file changes nothing.
    #[test]
    fn each_document_joins_at_the_end() {
        let dir = tmp("join");
        let save = |name: &str, text: &str| {
            let mut b = Session::new(wordcraft_doc::Document::default());
            b.run("file.new", &json!({})).unwrap();
            b.run("text.insert", &json!({"text": text})).unwrap();
            b.run("para.heading1", &json!({})).unwrap();
            let path = dir.join(name).to_string_lossy().into_owned();
            b.run("file.saveAs", &json!({"path": path})).unwrap();
            path
        };
        let a = save("a.docx", "Báo cáo chi nhánh A");
        let b = save("b.docx", "Báo cáo chi nhánh B");
        let mut s = Session::new(wordcraft_doc::Document::default());
        s.run("text.insert", &json!({"text": "Tổng hợp"})).unwrap();
        let before = body(&s);
        assert!(s.run(ID, &json!({"paths": [a.clone(), "/no/such/file.docx"]})).is_err());
        assert_eq!(body(&s), before, "a missing file changes nothing");
        s.run(ID, &json!({"paths": [a, b]})).unwrap();
        let text = body(&s);
        let (own, ia, ib) = (text.find("Tổng hợp").unwrap(), text.find("chi nhánh A").unwrap(), text.find("chi nhánh B").unwrap());
        assert!(own < ia && ia < ib, "{text:?}");
        let paras: Vec<&wordcraft_doc::Paragraph> =
            s.doc.body.iter().filter_map(|b| if let Block::Para(p) = &**b { Some(p) } else { None }).collect();
        let starts = |t: &str| paras.iter().find(|p| p.plain_text().contains(t)).unwrap();
        for t in ["chi nhánh A", "chi nhánh B"] {
            assert_eq!(starts(t).props.page_break_before, Some(true), "{t} starts a new page");
            let level = s.doc.styles.resolve_para(&starts(t).props).outline_level;
            assert_eq!(level, Some(0), "{t} is still a heading");
        }
        s.run("edit.undo", &json!({})).unwrap();
        assert_eq!(body(&s), before, "one undo step");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_paths_are_refused() {
        let mut s = Session::new(wordcraft_doc::Document::default());
        assert!(s.run(ID, &json!({})).is_err());
        assert!(s.run(ID, &json!({"paths": []})).is_err());
    }
}
