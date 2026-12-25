//! NexusOffice: opening a damaged Word file (`file.open`, `file.checkDamage`).

use serde_json::json;
use wordcraft_doc::{Document, StoryRef};

use super::scratch_dir;
use crate::Session;

/// A document of 300 lines as a package cut in the middle of its text.
fn cut_file(dir: &std::path::Path) -> (std::path::PathBuf, Vec<u8>) {
    let lines: Vec<String> = (0..300).map(|i| format!("Line {i} says {}", i * 7919)).collect();
    let mut bytes = crate::io::save_bytes("a.docx", &Document::from_text(&lines.join("\n"))).unwrap();
    let name = b"word/document.xml";
    let main = bytes.windows(name.len()).position(|w| w == name).unwrap() + name.len();
    let end = main + bytes[main..].windows(2).position(|w| w == b"PK").unwrap();
    bytes.truncate(main + (end - main) / 2);
    let path = dir.join("Report.docx");
    std::fs::write(&path, &bytes).unwrap();
    (path, bytes)
}

/// It opens as a new document that has no file, so Save can't write over the damaged one, and the
/// result says what was lost.
#[test]
fn a_damaged_file_opens_as_a_copy_and_is_never_written_over() {
    let dir = scratch_dir("damaged-open");
    let (path, bytes) = cut_file(&dir);
    let mut s = Session::new(Document::new());
    let r = s.run("file.open", &json!({"path": path.to_string_lossy()})).unwrap();
    assert_eq!(r["repaired"], json!(true), "{r}");
    assert!(r["lost"].as_array().unwrap().contains(&json!({"part": "word/document.xml", "state": "partial"})), "{r}");
    assert!(s.doc.plain_text(StoryRef::Body).starts_with("Line 0 says 0\nLine 1 says 7919\n"));
    assert_eq!((s.path.as_ref(), s.dirty), (None, true));
    assert!(s.disk_stamp.is_none(), "AutoSave has nothing to do with the damaged file");
    assert_eq!(s.documents()[0].title, "Report (Repaired)");
    assert_eq!(s.run("file.save", &json!({})).unwrap()["saved"], json!(false), "Save asks where to write");
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    // The copy is an ordinary document from here on.
    let copy = dir.join("Copy.docx");
    s.run("file.save", &json!({"path": copy.to_string_lossy()})).unwrap();
    let again = s.run("file.checkDamage", &json!({"path": copy.to_string_lossy()})).unwrap();
    assert_eq!((&again["damaged"], &again["lost"]), (&json!(false), &json!([])));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The check reports what an open would, and changes nothing.
#[test]
fn checking_a_file_opens_nothing() {
    let dir = scratch_dir("damaged-check");
    let (path, _) = cut_file(&dir);
    let mut s = Session::new(Document::from_text("mine"));
    let r = s.run("file.checkDamage", &json!({"path": path.to_string_lossy()})).unwrap();
    assert_eq!(r["damaged"], json!(true));
    assert!(r["words"].as_u64().unwrap() > 100 && !r["lost"].as_array().unwrap().is_empty(), "{r}");
    assert_eq!((s.documents().len(), s.doc.plain_text(StoryRef::Body).as_str(), s.dirty), (1, "mine", false));
    let _ = std::fs::remove_dir_all(&dir);
}

/// With no text left the error is the one an unreadable file always gave.
#[test]
fn a_file_with_nothing_to_read_is_refused_as_before() {
    let dir = scratch_dir("damaged-none");
    let path = dir.join("Report.docx");
    std::fs::write(&path, b"PK\x03\x04 nothing here").unwrap();
    let mut s = Session::new(Document::new());
    let e = s.run("file.open", &json!({"path": path.to_string_lossy()})).unwrap_err().to_string();
    assert_eq!(e, crate::io::open_path(&path).unwrap_err());
    let _ = std::fs::remove_dir_all(&dir);
}
