//! NexusOffice: `file.save` over a file another program changed: scripts write as before and are
//! told, `whenChanged: "refuse"` writes nothing.

use serde_json::json;
use wordcraft_doc::Document;

use super::scratch_dir;
use crate::Session;

#[test]
fn a_script_overwrites_and_is_told_unless_it_asks_to_be_refused() {
    let dir = scratch_dir("save-changed");
    let path = dir.join("a.docx");
    let bytes = |text: &str| crate::io::save_bytes("a.docx", &Document::from_text(text)).unwrap();
    let mut s = Session::new(Document::from_text("Mine"));
    let first = s.run("file.save", &json!({"path": path.to_string_lossy()})).unwrap();
    assert_eq!(first["changedOnDisk"], json!(false));

    std::fs::write(&path, bytes("Theirs, longer")).unwrap();
    let refused = s.run("file.save", &json!({"whenChanged": "refuse"})).unwrap();
    assert_eq!((&refused["saved"], &refused["changedOnDisk"]), (&json!(false), &json!(true)));
    assert_eq!(std::fs::read(&path).unwrap(), bytes("Theirs, longer"));

    let written = s.run("file.save", &json!({})).unwrap();
    assert_eq!((&written["saved"], &written["changedOnDisk"]), (&json!(true), &json!(true)));
    assert_ne!(std::fs::read(&path).unwrap(), bytes("Theirs, longer"));
    assert_eq!(s.run("file.save", &json!({})).unwrap()["changedOnDisk"], json!(false), "that version is ours");
    assert!(s.run("file.save", &json!({"whenChanged": "x"})).is_err());

    // A new time on the same bytes, as a sync client sets it, is no change, to AutoSave either.
    let time = |seconds: u64| {
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(seconds);
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(later).unwrap();
    };
    time(5);
    s.run("file.save", &json!({"ifUnchanged": true})).expect("nobody changed it");

    // The same size but other content is a change; AutoSave agrees with Save about it.
    let mut other = std::fs::read(&path).unwrap();
    let last = other.len() - 1;
    other[last] ^= 1;
    std::fs::write(&path, &other).unwrap();
    time(10);
    assert!(s.run("file.save", &json!({"ifUnchanged": true})).is_err());
    assert_eq!(s.run("file.save", &json!({"whenChanged": "refuse"})).unwrap()["changedOnDisk"], json!(true));
    assert_eq!(std::fs::read(&path).unwrap(), other);
    let _ = std::fs::remove_dir_all(&dir);
}
