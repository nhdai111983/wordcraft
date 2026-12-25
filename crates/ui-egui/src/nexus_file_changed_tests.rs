//! Save over a file another program changed: the window asks, and never writes over it unasked.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use egui_kittest::kittest::Queryable;
use serde_json::json;
use wordcraft_doc::{Document, StoryRef};
use wordcraft_engine::Session;

use crate::i18n::{Lang, set_current};
use crate::{Services, WordApp};

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("wordcraft-file-changed-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text_of(path: &Path) -> String {
    wordcraft_engine::io::open_path(path).unwrap().plain_text(StoryRef::Body).trim().to_string()
}

/// `path` opened and edited here, as a tab of the NexusOffice window: the thread still speaks
/// English, the window Vietnamese.
fn edited(path: &Path) -> WordApp {
    std::fs::write(path, wordcraft_engine::io::save_bytes("a.docx", &Document::from_text("Mine")).unwrap()).unwrap();
    set_current(Lang::EN);
    let mut app = WordApp::new(Session::new(Document::new()), Services::default());
    app.embedded = true;
    app.ui.language = "vi".into();
    app.run("file.open", json!({"path": path.to_string_lossy()})).unwrap();
    app.run("text.insert", json!({"text": "Edited "})).unwrap();
    app
}

/// Another program writes `text` to `path`, `later` seconds from now by the file's own time.
fn theirs(path: &Path, text: &str, later: u64) {
    std::fs::write(path, wordcraft_engine::io::save_bytes("a.docx", &Document::from_text(text)).unwrap()).unwrap();
    touch(path, later);
}

fn touch(path: &Path, later: u64) {
    std::fs::File::options().write(true).open(path).unwrap().set_modified(SystemTime::now() + Duration::from_secs(later)).unwrap();
}

fn asking(app: &WordApp) -> Option<&'static str> {
    app.dialog.as_ref().map(crate::dialogs::Dialog::name)
}

fn window(app: WordApp) -> egui_kittest::Harness<'static, WordApp> {
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    );
    h.run_steps(3);
    h
}

fn answer(app: &mut WordApp, answer: &str) -> serde_json::Value {
    app.run("ui.fileChanged", json!({"answer": answer})).unwrap()
}

#[test]
fn save_asks_in_vietnamese_and_cancel_writes_nothing() {
    let dir = Dir::new("ask");
    let path = dir.0.join("Tờ trình.docx");
    let mut app = edited(&path);
    theirs(&path, "Theirs", 10);
    app.run("file.save", json!({})).unwrap();
    assert_eq!(text_of(&path), "Theirs", "nothing is written before the answer");
    assert_eq!(asking(&app), Some("fileChanged"));
    let mut h = window(app);
    if crate::i18n::catalogs_embedded() {
        assert!(h.query_by_label_contains("đã bị chương trình khác sửa sau khi bạn mở").is_some());
        for button in ["Lưu tên khác…", "Ghi đè", "Hủy"] {
            assert!(h.query_by_role_and_label(egui::accesskit::Role::Button, button).is_some(), "{button}");
        }
    }
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert_eq!(asking(h.state()), None);
    assert!(h.state().session.dirty);
    assert_eq!(text_of(&path), "Theirs");
    // The question is asked again: Cancel accepted nothing.
    h.state_mut().run("file.save", json!({})).unwrap();
    assert_eq!(asking(h.state()), Some("fileChanged"));
    set_current(Lang::EN);
}

/// Closing the tab, Save, Cancel: the tab stays open with its changes. Overwrite then closes it.
#[test]
fn closing_stops_at_cancel_and_goes_on_after_overwrite() {
    let dir = Dir::new("close");
    let path = dir.0.join("a.docx");
    let mut app = edited(&path);
    theirs(&path, "Theirs", 10);
    assert!(!app.close_requested());
    app.run("ui.saveChanges", json!({"answer": "save"})).unwrap();
    assert_eq!(asking(&app), Some("fileChanged"));
    answer(&mut app, "cancel");
    assert_eq!((asking(&app), app.quit_requested, app.session.dirty), (None, false, true));
    assert_eq!(text_of(&path), "Theirs");

    assert!(!app.close_requested());
    app.run("ui.saveChanges", json!({"answer": "save"})).unwrap();
    answer(&mut app, "overwrite");
    assert!(app.quit_requested);
    assert_eq!(text_of(&path), "Edited Mine");
}

#[test]
fn overwrite_writes_and_the_next_save_asks_nothing() {
    let dir = Dir::new("overwrite");
    let path = dir.0.join("a.docx");
    let mut app = edited(&path);
    theirs(&path, "Theirs", 10);
    app.run("file.save", json!({})).unwrap();
    answer(&mut app, "overwrite");
    assert_eq!((text_of(&path).as_str(), app.session.dirty), ("Edited Mine", false));
    app.run("text.insert", json!({"text": "More "})).unwrap();
    app.run("file.save", json!({})).unwrap();
    assert_eq!(asking(&app), None);
    assert!(text_of(&path).contains("More"));
}

/// The user agreed to lose one version, not the one written while the question was open.
#[test]
fn a_second_change_while_asking_asks_again() {
    let dir = Dir::new("twice");
    let path = dir.0.join("a.docx");
    let mut app = edited(&path);
    theirs(&path, "Theirs", 10);
    app.run("file.save", json!({})).unwrap();
    theirs(&path, "Theirs again", 20);
    answer(&mut app, "overwrite");
    assert_eq!(asking(&app), Some("fileChanged"));
    assert_eq!((text_of(&path).as_str(), app.session.dirty), ("Theirs again", true));
    answer(&mut app, "overwrite");
    assert_eq!((asking(&app), text_of(&path).as_str()), (None, "Edited Mine"));
}

/// A sync client sets the file's time again, its content the same: nobody's work is at stake.
#[test]
fn a_new_time_on_the_same_content_asks_nothing() {
    let dir = Dir::new("touched");
    let path = dir.0.join("a.docx");
    let mut app = edited(&path);
    for text in ["", "More "] {
        // First as it was opened, then as it was saved here.
        app.run("text.insert", json!({"text": text})).unwrap();
        touch(&path, 10);
        app.run("file.save", json!({})).unwrap();
        assert_eq!((asking(&app), app.session.dirty), (None, false));
    }
    assert!(text_of(&path).contains("More"));
}

#[test]
fn a_removed_file_is_written_again_without_a_question() {
    let dir = Dir::new("removed");
    let path = dir.0.join("a.docx");
    let mut app = edited(&path);
    std::fs::remove_file(&path).unwrap();
    app.run("file.save", json!({})).unwrap();
    assert_eq!((asking(&app), text_of(&path).as_str()), (None, "Edited Mine"));
}

/// Save under another name suggests one of its own, and a cancelled picker leaves all as it was.
#[test]
fn another_name_keeps_both_versions() {
    let dir = Dir::new("other-name");
    let path = dir.0.join("a.docx");
    let mut app = edited(&path);
    theirs(&path, "Theirs", 10);
    let suggested = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let seen = suggested.clone();
    app.services.pick_save = Some(Box::new(move |name| {
        *seen.borrow_mut() = name.to_string();
        None
    }));
    assert!(!app.close_requested());
    app.run("ui.saveChanges", json!({"answer": "save"})).unwrap();
    answer(&mut app, "saveAs");
    assert!(suggested.borrow().ends_with(".docx") && *suggested.borrow() != "a.docx", "{suggested:?}");
    assert_eq!((app.quit_requested, app.session.dirty, app.session.path.as_deref()), (false, true, Some(path.as_path())));

    let mine = dir.0.join("mine.docx");
    let picked = mine.to_string_lossy().to_string();
    app.services.pick_save = Some(Box::new(move |_| Some(picked.clone())));
    app.run("file.save", json!({})).unwrap();
    answer(&mut app, "saveAs");
    assert_eq!((text_of(&path).as_str(), text_of(&mine).as_str()), ("Theirs", "Edited Mine"));
    assert_eq!(app.session.path.as_deref(), Some(mine.as_path()));
}
