//! `convert --repair`: what can be read of a damaged Word file.
use std::process::{Command, Output};

use wordcraft_doc::Document;

fn convert(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wordcraft-cli")).arg("convert").args(args).output().unwrap()
}

#[test]
fn a_damaged_file_is_converted_only_when_asked_and_never_written_over() {
    let dir = std::env::temp_dir().join(format!("wc-convert-repair-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let lines: Vec<String> = (0..300).map(|i| format!("Line {i} says {}", i * 7919)).collect();
    let good = wordcraft_engine::io::save_bytes("a.docx", &Document::from_text(&lines.join("\n"))).unwrap();
    // Without the parts behind the text: the package's end, and its directory.
    let name = b"word/document.xml";
    let main = good.windows(name.len()).position(|w| w == name).unwrap() + name.len();
    let end = main + good[main..].windows(2).position(|w| w == b"PK").unwrap();
    let (input, out) = (dir.join("in.docx"), dir.join("out.txt"));
    std::fs::write(&input, &good[..main + (end - main) / 2]).unwrap();

    let plain = convert(&[input.as_ref(), out.as_ref()]);
    assert_eq!(plain.status.code(), Some(1));
    assert!(!out.exists());

    let repaired = convert(&[input.as_ref(), out.as_ref(), "--repair".as_ref()]);
    let stderr = String::from_utf8_lossy(&repaired.stderr);
    assert_eq!(repaired.status.code(), Some(0), "{stderr}");
    assert!(stderr.contains("partial: word/document.xml"), "{stderr}");
    assert!(std::fs::read_to_string(&out).unwrap().starts_with("Line 0 says 0"));

    let before = std::fs::read(&input).unwrap();
    assert_eq!(convert(&[input.as_ref(), input.as_ref(), "--repair".as_ref()]).status.code(), Some(1));
    assert_eq!(std::fs::read(&input).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}
