//! NexusOffice: `file.save` over a file another program changed: scripts write as before and are
//! told, `whenChanged: "refuse"` writes nothing.

use serde_json::json;
use wordcraft_doc::Document;

use super::scratch_dir;
use crate::Session;

/// A stamp handed to another process as JSON says of the file what the first one would.
#[test]
fn a_stamp_written_out_and_read_back_still_tells_a_change() {
    use crate::io::{FileStamp, changed_on_disk, file_version};
    use std::time::{Duration, SystemTime};

    let dir = scratch_dir("stamp-json");
    let path = dir.join("a.txt");
    let set = |time: SystemTime| std::fs::File::options().write(true).open(&path).unwrap().set_modified(time).unwrap();
    let moved = |stamp: &FileStamp| serde_json::from_str::<FileStamp>(&serde_json::to_string(stamp).unwrap()).unwrap();
    std::fs::write(&path, "Mine").unwrap();
    let time = SystemTime::UNIX_EPOCH + Duration::new(1_798_000_000, 123_456_700);
    set(time);
    let first = file_version(&path).unwrap();
    let stamp = moved(&first);
    assert_eq!(stamp, first, "the time to its last digit");
    assert!(!changed_on_disk(&path, &stamp), "untouched");
    set(time + Duration::from_nanos(100));
    assert_ne!(file_version(&path), Some(stamp), "a fraction of a second is seen");
    assert!(!changed_on_disk(&path, &stamp), "only the time");
    std::fs::write(&path, "Them").unwrap();
    set(time + Duration::from_secs(5));
    assert!(changed_on_disk(&path, &stamp), "other content of the same size");

    // A time before 1970 is left out, and the content decides.
    set(SystemTime::UNIX_EPOCH - Duration::from_secs(1_000));
    let old = moved(&file_version(&path).unwrap());
    assert!(!changed_on_disk(&path, &old));
    std::fs::write(&path, "Mine").unwrap();
    assert!(changed_on_disk(&path, &old));

    // Junk is an error or a stamp without a time, never a panic.
    for time in ["null", r#"{"secs":18446744073709551615,"nanos":0}"#, r#"{"secs":18446744073709551615,"nanos":4294967295}"#, "-1", "\"x\""] {
        if let Ok(stamp) = serde_json::from_str::<FileStamp>(&format!(r#"{{"len":4,"modified":{time},"content":null}}"#)) {
            assert!(changed_on_disk(&path, &stamp), "{time}");
        }
    }
    for junk in ["", "{}", "[]", r#"{"len":-1}"#, r#"{"len":"4","content":1.5}"#] {
        assert!(serde_json::from_str::<FileStamp>(junk).is_err(), "{junk}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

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

    // A new time on the same bytes, as a sync client sets it, is no change.
    let time = |seconds: u64| {
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(seconds);
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(later).unwrap();
    };
    time(5);
    assert_eq!(s.run("file.save", &json!({"whenChanged": "refuse"})).unwrap()["saved"], json!(true));

    // The same size but other content is a change, to Save and to AutoSave.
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
