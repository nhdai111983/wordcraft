//! NexusOffice: a damaged Word file opens as a new document with what could be read of it
//! (`file.open` says `repaired`). This tells the user so, and which parts are lost, in words
//! rather than part names.

use serde_json::Value;

use crate::WordApp;
use crate::dialogs::Dialog;
use crate::i18n::fmt;
use crate::widgets::primary_button;

/// What a part of the package is to the user.
fn what(part: &str) -> &'static str {
    let part = part.to_ascii_lowercase();
    let file = part.rsplit('/').next().unwrap_or("");
    if part == "word/document.xml" {
        tl!("Some of the text")
    } else if part.ends_with("_rels/document.xml.rels") {
        tl!("Links to pictures, headers and footers")
    } else if part.starts_with("word/media/") {
        tl!("Pictures")
    } else if file.starts_with("styles") {
        tl!("Styles")
    } else if file.starts_with("numbering") {
        tl!("Bullets and list numbering")
    } else if file.starts_with("header") || file.starts_with("footer") {
        tl!("Headers and footers")
    } else if file.starts_with("footnotes") || file.starts_with("endnotes") {
        tl!("Footnotes and endnotes")
    } else if file.starts_with("comments") {
        tl!("Comments")
    } else if part.starts_with("word/charts/") || part.starts_with("word/diagrams/") {
        tl!("Charts and diagrams")
    } else {
        tl!("Other parts of the file")
    }
}

/// One line per kind of content lost, in the order found, with how many parts it stands for.
fn summary(lost: &Value) -> Vec<String> {
    let mut kinds: Vec<(&'static str, usize)> = Vec::new();
    for part in lost.as_array().into_iter().flatten().filter_map(|l| l.get("part").and_then(Value::as_str)) {
        let what = what(part);
        match kinds.iter_mut().find(|(k, _)| *k == what) {
            Some((_, n)) => *n = n.saturating_add(1),
            None => kinds.push((what, 1)),
        }
    }
    kinds.into_iter().map(|(what, n)| if n > 1 { format!("{what} ({n})") } else { what.to_string() }).collect()
}

/// After `id` opened `path` with `result`: names a repaired copy in the interface language and
/// says what it is.
pub(crate) fn opened(app: &mut WordApp, id: &str, path: &str, result: &Value) {
    if result.get("repaired").and_then(Value::as_bool) != Some(true) {
        return;
    }
    let path = std::path::Path::new(path);
    if id == "file.open" {
        let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        app.session.file_name = Some(fmt(tl!("{name} (Repaired)"), &[("name", &stem)]));
    }
    let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    app.dialog = Some(Dialog::Repaired { name, lost: summary(result.get("lost").unwrap_or(&Value::Null)) });
}

/// The dialog's body. Returns true to close.
pub(crate) fn body(ui: &mut egui::Ui, name: &str, lost: &[String]) -> bool {
    ui.set_max_width(420.0);
    let text = fmt(tl!("{name} is damaged. What could be read is open as a new document."), &[("name", &crate::i18n::isolate_path(name))]);
    ui.add(egui::Label::new(egui::RichText::new(text).font(crate::theme::semibold(14.0))).wrap());
    if lost.is_empty() {
        ui.add(egui::Label::new(tl!("Nothing seems to be missing.")).wrap());
    } else {
        ui.label(tl!("Lost, in whole or in part:"));
        for line in lost {
            ui.add(egui::Label::new(format!("•  {line}")).wrap());
        }
    }
    ui.add(egui::Label::new(tl!("The original file is unchanged. Check the document, then save it under a new name.")).wrap());
    let ok = crate::dialogs::button_row(ui, |ui| {
        let ok = ui.add(primary_button(ui, tl!("OK")));
        // Enter answers it, and a screen reader starts here.
        if ui.memory(|m| m.focused().is_none()) {
            ok.request_focus();
        }
        ok.clicked()
    });
    ok || crate::dialogs::cancel_key_pressed(ui)
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable;
    use serde_json::json;
    use wordcraft_engine::Session;

    use crate::dialogs::Dialog;
    use crate::{Services, WordApp};

    /// A damaged file opened from the window: the dialog says what is lost in the interface
    /// language, and the document has a name but no file.
    #[test]
    fn a_damaged_file_says_what_is_lost() {
        let mut parts = Vec::new();
        let sound = wordcraft_engine::io::save_bytes("a.docx", &wordcraft_doc::Document::from_text("Kept text")).unwrap();
        let mut zip = craft_zip::Archive::open(&sound, craft_zip::Limits { max_entries: 100, max_total_bytes: 1 << 24 }).unwrap();
        let names: Vec<String> = zip.names().map(|n| n.into_owned()).filter(|n| n != "word/styles.xml").collect();
        for n in names {
            let data = zip.read(&n, 1 << 24).unwrap().unwrap();
            parts.push((n, data));
        }
        let mut out = craft_zip::Writer::new();
        for (n, data) in &parts {
            out.add(n, data, craft_zip::Compression::Deflated).unwrap();
        }
        let data = wordcraft_engine::cmd::insert::base64_encode(&out.finish().unwrap());

        let mut app = WordApp::new(Session::new(wordcraft_doc::Document::new()), Services::default());
        app.ui.language = "vi".into();
        crate::i18n::set_current(crate::i18n::Lang::from_pref("vi"));
        app.run("file.open", json!({"path": "Báo cáo.docx", "data": data})).unwrap();
        assert_eq!(app.title_stem(), "Báo cáo (đã sửa)");
        assert!(app.session.path.is_none());
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
            |ui, app: &mut WordApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
        h.run_steps(3);
        assert!(h.query_all_by_label_contains("Kiểu").next().is_some(), "the styles are named");
        assert!(h.query_by_label_contains("Tệp gốc vẫn giữ nguyên").is_some());
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert!(!matches!(h.state().dialog, Some(Dialog::Repaired { .. })), "Enter closes it");
        crate::i18n::set_current(crate::i18n::Lang::EN);
    }
}
