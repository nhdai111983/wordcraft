//! NexusOffice (W1.2): split a document at its headings, each part a document of its own,
//! written beside each other in a folder. Every part keeps the styles, numbering, headers,
//! footers and page setup of its own pages, and only the comments, notes and pictures its text
//! has; the open document doesn't change.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};
use wordcraft_doc::{Block, Blocks, Document, InlineObject, PartKind, SectionProps, StoryRef, section::HeaderSet};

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
    let sections = full_sections(&s.doc);
    let mut files = Vec::new();
    for (k, (title, start, blocks)) in parts.into_iter().take(MAX_PARTS).enumerate() {
        let part = part_document(&s.doc, &sections, start, blocks);
        let label = if title.is_empty() { format!("{k:02}") } else { format!("{k:02} {}", short(&title)) };
        let path = free_path(Path::new(dir), &format!("{} - {}", safe(&stem), safe(&label)));
        let bytes = crate::io::save_bytes(&path, &part).map_err(CmdError::Params)?;
        crate::io::write_file(&path, &bytes).map_err(|e| CmdError::Params(format!("couldn't write {path}: {e}")))?;
        files.push(path);
    }
    Ok(json!({ "files": files }))
}

/// The body cut before each paragraph whose style makes it a heading of `level` or above:
/// (heading text, index of its first block, blocks) per part; the part before the first heading has no title and is
/// left out when it holds nothing: no text, no picture or other object, no section break.
fn parts(doc: &Document, level: u8) -> Vec<(String, usize, Blocks)> {
    let mut out: Vec<(String, usize, Blocks)> = vec![(String::new(), 0, Vec::new())];
    for (i, b) in doc.body.iter().enumerate() {
        if let Block::Para(p) = &**b
            && doc.styles.resolve_para(&p.props).outline_level.is_some_and(|l| l < level)
        {
            out.push((p.plain_text().trim().to_string(), i, Vec::new()));
        }
        if let Some(last) = out.last_mut() {
            last.2.push(b.clone());
        }
    }
    let intro_empty = out.first().is_some_and(|(_, _, blocks)| {
        blocks.iter().all(|b| matches!(&**b, Block::Para(p) if p.plain_text().trim().is_empty() && p.objects.is_empty() && p.section.is_none()))
    });
    if intro_empty {
        out.remove(0);
    }
    out
}

/// The document's sections with the headers and footers each one shows (a section without its
/// own takes the previous section's), and the last body block of each.
fn full_sections(doc: &Document) -> Vec<(usize, SectionProps)> {
    let (mut headers, mut footers) = (HeaderSet::default(), HeaderSet::default());
    let mut out = Vec::new();
    for (end, sec) in doc.sections() {
        let mut sec = sec.clone();
        for (own, shown) in [(&mut sec.headers, &mut headers), (&mut sec.footers, &mut footers)] {
            own.default = own.default.or(shown.default);
            own.first = own.first.or(shown.first);
            own.even = own.even.or(shown.even);
            *shown = *own;
        }
        out.push((end, sec));
    }
    out
}

/// The document one part becomes: the body blocks from `start`, with the page setup they have
/// in `doc` (`sections`, from [`full_sections`]) and without what only the other parts show.
fn part_document(doc: &Document, sections: &[(usize, SectionProps)], start: usize, blocks: Blocks) -> Document {
    let mut part = doc.clone();
    let last = (start + blocks.len()).saturating_sub(1);
    part.body = blocks;
    let mut began_before = sections.iter().rfind(|(end, _)| *end < start).map_or(0, |(end, _)| end + 1) < start;
    // A section's properties sit on its last paragraph: where that one is in another part, the
    // part's own last section takes them, and so it does when the part ends with its section.
    for (end, sec) in sections.iter().filter(|(end, _)| *end >= start) {
        let mut sec = sec.clone();
        // A different first page belongs to the page the section starts on.
        sec.title_page &= !std::mem::take(&mut began_before);
        let mark = end.checked_sub(start).and_then(|i| part.body.get_mut(i)).map(Arc::make_mut);
        if *end >= last {
            if let Some(Block::Para(p)) = mark {
                p.section = None;
            }
            part.last_section = sec;
            break;
        }
        if let Some(Block::Para(p)) = mark {
            p.section = Some(Box::new(sec));
        }
    }
    drop_unshown(&mut part);
    part
}

/// Drops the comments, notes, headers, footers, text boxes and pictures nothing in `doc` shows.
fn drop_unshown(doc: &mut Document) {
    let mut comments = BTreeSet::new();
    let mut stories = doc.counted_stories();
    stories.extend(doc.shown_stories());
    for story in stories {
        each_object(doc.story(story).into_iter().flatten(), &mut |o| {
            if let InlineObject::CommentStart { id } | InlineObject::CommentEnd { id } = o {
                comments.insert(*id);
            }
        });
    }
    // A reply without marks of its own stays with the comment it answers.
    loop {
        let replies: Vec<u32> = doc
            .comments
            .iter()
            .filter(|(id, c)| !comments.contains(id) && c.parent.is_some_and(|p| comments.contains(&p)))
            .map(|(id, _)| *id)
            .collect();
        if replies.is_empty() {
            break;
        }
        comments.extend(replies);
    }
    doc.comments.retain(|id, _| comments.contains(id));
    let mut kept: BTreeSet<u32> = doc.comments.values().map(|c| c.part).collect();
    for (_, sec) in doc.sections() {
        for set in [&sec.headers, &sec.footers] {
            kept.extend([set.default, set.first, set.even].into_iter().flatten());
        }
    }
    doc.parts.retain(|id, p| !matches!(p.kind, PartKind::Header | PartKind::Footer | PartKind::Comment) || kept.contains(id));
    // The notes of the headers and comments that stay, besides the body's.
    let shown: BTreeSet<StoryRef> = doc.counted_stories().into_iter().chain(doc.shown_stories()).collect();
    doc.parts.retain(|id, p| !matches!(p.kind, PartKind::Footnote | PartKind::Endnote) || shown.contains(&StoryRef::Part(*id)));
    doc.prune_text_boxes();
}

/// Each object in the paragraphs of `blocks`, those in tables too.
fn each_object<'a>(blocks: impl Iterator<Item = &'a Arc<Block>>, f: &mut dyn FnMut(&InlineObject)) {
    let mut todo: Vec<&Arc<Block>> = blocks.collect();
    while let Some(b) = todo.pop() {
        match &**b {
            Block::Para(p) => p.objects.iter().for_each(&mut *f),
            Block::Table(t) => todo.extend(t.rows.iter().flat_map(|r| r.cells.iter()).flat_map(|c| c.blocks.iter())),
        }
    }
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
        let headed = all.iter().filter(|(t, _, _)| !t.is_empty()).count();
        assert!(all.len() > headed, "the cover is a part too: {:?}", all.iter().map(|(t, _, _)| t).collect::<Vec<_>>());
        let blocks: usize = all.iter().map(|(_, _, b)| b.len()).sum();
        assert_eq!(blocks, s.doc.body.len(), "every block lands in some part");
    }

    /// A chapter's file carries its own comments, notes and pictures and none of the others',
    /// and its pages keep their setup: the paper of the section it sits in, also when that
    /// section ends in a later chapter, and the header it shares with the section before.
    #[test]
    fn a_part_has_only_what_its_chapter_shows() {
        let mut s = Session::new(Document::from_text("Chương 1\nNội dung một\nChương 2\nNội dung hai\nChương 3\nNội dung ba\n"));
        for i in [0, 2, 4] {
            crate::cmd::para::set_heading(&mut s, StoryRef::Body, &wordcraft_doc::Path::top(i), Some(1)).unwrap();
        }
        for (block, note) in [(1, "một"), (5, "ba")] {
            for (id, text) in [("review.newComment", "Nhận xét"), ("references.footnote", "Chú thích")] {
                s.sel = crate::session::Selection::caret(wordcraft_doc::Pos::body(block, 3));
                s.run(id, &json!({"text": format!("{text} {note}")})).unwrap();
            }
        }
        s.sel = crate::session::Selection::caret(wordcraft_doc::Pos::body(0, 0));
        s.run("insert.header", &json!({"text": "Đầu trang chung"})).unwrap();
        // Chapters 1 and 2 lie on wide pages, chapter 3 on tall ones with the same header.
        let mut wide = s.doc.last_section.clone();
        wide.set_landscape(true);
        if let Some(Block::Para(p)) = s.doc.body.get_mut(3).map(Arc::make_mut) {
            p.section = Some(Box::new(wide));
        }
        (s.doc.last_section.headers, s.doc.last_section.footers) = Default::default();
        let dir = tmp("own");
        let r = s.run(ID, &json!({"dir": dir.to_string_lossy()})).unwrap();
        let read = |i: usize| {
            let mut back = Session::new(Document::new());
            back.run("file.open", &json!({"path": r["files"][i]})).unwrap();
            let stories: String = back.doc.parts.keys().map(|id| back.doc.plain_text(StoryRef::Part(*id)) + "\n").collect();
            (back.doc.last_section.landscape, back.doc.sections().len(), back.doc.comments.len(), stories)
        };
        let (one, two, three) = (read(0), read(1), read(2));
        assert_eq!((one.0, two.0, three.0), (true, true, false), "each chapter keeps its paper");
        assert_eq!((one.1, two.1, three.1), (1, 1, 1), "no blank section trails a chapter");
        assert_eq!((one.2, two.2, three.2), (1, 0, 1), "each comment goes with its chapter");
        for (n, part) in [&one, &two, &three].into_iter().enumerate() {
            assert!(part.3.contains("Đầu trang chung"), "chapter {n} has its header: {}", part.3);
        }
        assert!(one.3.contains("Chú thích một") && !one.3.contains("ba"), "{}", one.3);
        assert!(!two.3.contains("Chú thích") && !two.3.contains("Nhận xét"), "{}", two.3);
        assert!(three.3.contains("Chú thích ba") && !three.3.contains("một"), "{}", three.3);
        let _ = std::fs::remove_dir_all(&dir);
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
