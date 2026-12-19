//! NexusOffice (W1.2): split a document at its headings, each part a document of its own,
//! written beside each other in a folder. Every part keeps the styles, numbering, headers,
//! footers and page setup; the open document doesn't change.

use std::path::Path;

use serde_json::{Value, json};
use wordcraft_doc::{Block, Document};

use crate::{CmdError, CmdResult, CommandSpec, Session, p};

pub const ID: &str = "file.splitDocument";

/// The most files one split writes.
const MAX_PARTS: usize = 500;
/// The most characters of a heading a file name takes.
const MAX_NAME: usize = 60;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new(ID, "Split Document", "File › Export", split)
            .params(r#"{"dir": string, "level"?: 1-9 (default 1)} → {"files": [path]}: writes the document as several .docx files in `dir`, a new one starting at each heading of `level` or above ("<document> - 01 <heading>.docx"; text before the first heading is "00"), never over an existing file. The open document doesn't change"#)
            .pure(),
    ]
}

fn split(s: &mut Session, v: &Value) -> CmdResult {
    let dir = p::str(v, "dir").map(str::trim).filter(|d| !d.is_empty()).ok_or_else(|| CmdError::Params("missing `dir`".into()))?;
    if !Path::new(dir).is_dir() {
        return Err(CmdError::Params(format!("`{dir}` is not a folder")));
    }
    let level = match v.get("level") {
        None | Some(Value::Null) => 1,
        Some(l) => l.as_u64().filter(|n| (1..=9).contains(n)).ok_or_else(|| CmdError::Params("`level` is 1 to 9".into()))? as u8,
    };
    let parts = parts(&s.doc, level);
    if parts.len() < 2 {
        return Err(CmdError::Params(format!("no heading of level {level} to split at")));
    }
    let stem = s.path.as_deref().and_then(Path::file_stem).and_then(|x| x.to_str()).unwrap_or("Document").to_string();
    let mut files = Vec::new();
    for (k, (title, blocks)) in parts.into_iter().take(MAX_PARTS).enumerate() {
        let mut part = s.doc.clone();
        part.body = blocks;
        let label = if title.is_empty() { format!("{k:02}") } else { format!("{k:02} {}", short(&title)) };
        let path = free_path(Path::new(dir), &format!("{} - {}", safe(&stem), safe(&label)));
        let bytes = crate::io::save_bytes(&path, &part).map_err(CmdError::Params)?;
        crate::io::write_file(&path, &bytes).map_err(|e| CmdError::Params(format!("couldn't write {path}: {e}")))?;
        files.push(path);
    }
    Ok(json!({ "files": files }))
}

/// The body cut before each paragraph whose style makes it a heading of `level` or above:
/// (heading text, blocks) per part; the part before the first heading has no title and is
/// left out when it holds nothing: no text, no picture or other object, no section break.
fn parts(doc: &Document, level: u8) -> Vec<(String, wordcraft_doc::Blocks)> {
    let mut out: Vec<(String, wordcraft_doc::Blocks)> = vec![(String::new(), Vec::new())];
    for b in &doc.body {
        if let Block::Para(p) = &**b
            && doc.styles.resolve_para(&p.props).outline_level.is_some_and(|l| l < level)
        {
            out.push((p.plain_text().trim().to_string(), Vec::new()));
        }
        if let Some(last) = out.last_mut() {
            last.1.push(b.clone());
        }
    }
    let intro_empty = out.first().is_some_and(|(_, blocks)| {
        blocks.iter().all(|b| matches!(&**b, Block::Para(p) if p.plain_text().trim().is_empty() && p.objects.is_empty() && p.section.is_none()))
    });
    if intro_empty {
        out.remove(0);
    }
    out
}

fn short(text: &str) -> String {
    let t: String = text.chars().take(MAX_NAME).collect();
    t.trim().to_string()
}

/// `name` without the characters a Windows file name can't hold.
fn safe(name: &str) -> String {
    let cleaned: String =
        name.chars().map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() { '_' } else { c }).collect();
    let trimmed = cleaned.trim().trim_end_matches('.').to_string();
    if trimmed.is_empty() { "_".into() } else { trimmed }
}

/// `<dir>/<base>.docx`, or `<base> (2).docx`… when that is taken.
fn free_path(dir: &Path, base: &str) -> String {
    let mut n = 1;
    loop {
        let file = if n == 1 { format!("{base}.docx") } else { format!("{base} ({n}).docx") };
        let path = dir.join(file);
        if !path.exists() || n > 999 {
            return path.to_string_lossy().into_owned();
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordcraft_doc::StoryRef;

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("wc-split-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A report with an introduction and two chapters: three files, each starting at its
    /// heading, holding the text up to the next one; the open document is unchanged.
    #[test]
    fn each_heading_starts_a_document() {
        let mut s = Session::new(Document::from_text("Lời nói đầu\nChương 1: Tổng quan\nNội dung một\nChương 2: Kết quả\nNội dung hai\n"));
        for i in [1, 3] {
            crate::cmd::para::set_heading(&mut s, StoryRef::Body, &wordcraft_doc::Path::top(i), Some(1)).unwrap();
        }
        let before = s.doc.plain_text(StoryRef::Body);
        let dir = tmp("each");
        let r = s.run(ID, &json!({"dir": dir.to_string_lossy()})).unwrap();
        let files: Vec<String> = r["files"].as_array().unwrap().iter().map(|f| f.as_str().unwrap().to_string()).collect();
        assert_eq!(files.len(), 3, "{files:?}");
        assert!(files[1].contains("01 Chương 1_ Tổng quan") || files[1].contains("01 Chương 1"), "{files:?}");
        let mut back = Session::new(Document::new());
        back.run("file.open", &json!({"path": files[2]})).unwrap();
        let text = back.doc.plain_text(StoryRef::Body);
        assert!(text.starts_with("Chương 2") && text.contains("Nội dung hai") && !text.contains("Nội dung một"), "{text}");
        assert_eq!(s.doc.plain_text(StoryRef::Body), before, "the open document is untouched");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A cover holding no text but a section break (its page setup) before the first heading
    /// is a part of its own, not dropped.
    #[test]
    fn a_cover_without_text_is_kept() {
        let mut doc = Document::from_text("\nChương 1\nNội dung một\nChương 2\nNội dung hai\n");
        if let Some(Block::Para(p)) = doc.body.first_mut().map(std::sync::Arc::make_mut) {
            p.section = Some(Box::new(wordcraft_doc::SectionProps::default()));
        }
        let mut s = Session::new(doc);
        for i in [1, 3] {
            crate::cmd::para::set_heading(&mut s, StoryRef::Body, &wordcraft_doc::Path::top(i), Some(1)).unwrap();
        }
        let all = parts(&s.doc, 2);
        let headed = all.iter().filter(|(t, _)| !t.is_empty()).count();
        assert!(all.len() > headed, "the cover is a part too: {:?}", all.iter().map(|(t, _)| t).collect::<Vec<_>>());
        let blocks: usize = all.iter().map(|(_, b)| b.len()).sum();
        assert_eq!(blocks, s.doc.body.len(), "every block lands in some part");
    }

    #[test]
    fn a_document_without_headings_or_a_folder_is_refused() {
        let mut s = Session::new(Document::from_text("Một đoạn\nHai đoạn\n"));
        let dir = tmp("none");
        assert!(s.run(ID, &json!({"dir": dir.to_string_lossy()})).is_err(), "nothing to split at");
        assert!(s.run(ID, &json!({})).is_err());
        assert!(s.run(ID, &json!({"dir": dir.to_string_lossy(), "level": 0})).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
