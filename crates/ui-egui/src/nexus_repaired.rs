//! NexusOffice: a damaged Word file opens as a new document with what could be read of it
//! (`file.open` says `repaired`). This tells the user so, and which parts are lost, in words
//! rather than part names.

use serde_json::Value;

use crate::WordApp;
use crate::dialogs::Dialog;
use crate::i18n::fmt;
use crate::widgets::primary_button;

/// The kinds of content a damaged file loses, in the words the dialog uses, each with the parts it
/// stands for: the first whose test takes the part's name (lower case) and its last piece. The
/// last takes any part.
const KINDS: &[(&str, fn(&str, &str) -> bool)] = &[
    ("Some of the text", |part, _| part == "word/document.xml"),
    ("Links to pictures, headers and footers", |part, _| part.ends_with("_rels/document.xml.rels")),
    ("Pictures", |part, _| part.starts_with("word/media/")),
    ("Styles", |_, file| file.starts_with("styles")),
    ("Bullets and list numbering", |_, file| file.starts_with("numbering")),
    ("Headers and footers", |_, file| file.starts_with("header") || file.starts_with("footer")),
    ("Footnotes and endnotes", |_, file| file.starts_with("footnotes") || file.starts_with("endnotes")),
    ("Comments", |_, file| file.starts_with("comments")),
    ("Charts and diagrams", |part, _| part.starts_with("word/charts/") || part.starts_with("word/diagrams/")),
    ("Other parts of the file", |_, _| true),
];

/// The kinds of content lost, in the order found, with how many parts each stands for. In English:
/// they are translated where they are drawn.
fn summary(lost: &Value) -> Vec<(&'static str, usize)> {
    let mut kinds: Vec<(&'static str, usize)> = Vec::new();
    for part in lost.as_array().into_iter().flatten().filter_map(|l| l.get("part").and_then(Value::as_str)) {
        let part = part.to_ascii_lowercase();
        let file = part.rsplit('/').next().unwrap_or("");
        let Some((what, _)) = KINDS.iter().find(|(_, takes)| takes(&part, file)) else { continue };
        match kinds.iter_mut().find(|(k, _)| k == what) {
            Some((_, n)) => *n = n.saturating_add(1),
            None => kinds.push((what, 1)),
        }
    }
    kinds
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
        // In this window's language: a file opened into a window that hasn't drawn yet (a new tab
        // of the NexusOffice window) would otherwise be named in whichever the thread last drew in.
        let lang = crate::i18n::Lang::from_pref(&app.ui.language);
        app.session.file_name = Some(fmt(crate::i18n::tr(lang, "{name} (Repaired)"), &[("name", &stem)]));
    }
    let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    app.dialog = Some(Dialog::Repaired { name, lost: summary(result.get("lost").unwrap_or(&Value::Null)) });
}

/// The dialog's body. Returns true to close.
pub(crate) fn body(ui: &mut egui::Ui, name: &str, lost: &[(&'static str, usize)]) -> bool {
    ui.set_max_width(420.0);
    let text = fmt(tl!("{name} is damaged. What could be read is open as a new document."), &[("name", &crate::i18n::isolate_path(name))]);
    ui.add(egui::Label::new(egui::RichText::new(text).font(crate::theme::semibold(14.0))).wrap());
    if lost.is_empty() {
        ui.add(egui::Label::new(tl!("Nothing seems to be missing.")).wrap());
    } else {
        ui.label(tl!("Lost, in whole or in part:"));
        for (what, n) in lost {
            let what = tl!(what);
            ui.add(egui::Label::new(if *n > 1 { format!("•  {what} ({n})") } else { format!("•  {what}") }).wrap());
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
    use egui_kittest::kittest::{NodeT, Queryable};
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

    /// A part of every kind the dialog tells apart, two of each.
    const PARTS: &[&str] = &[
        "word/document.xml",
        "WORD/document.xml",
        "word/_rels/document.xml.rels",
        "Word/_rels/document.xml.rels",
        "word/media/image1.png",
        "word/media/image2.png",
        "word/styles.xml",
        "word/stylesWithEffects.xml",
        "word/numbering.xml",
        "word/numbering2.xml",
        "word/header1.xml",
        "word/footer1.xml",
        "word/footnotes.xml",
        "word/endnotes.xml",
        "word/comments.xml",
        "word/commentsExtended.xml",
        "word/charts/chart1.xml",
        "word/diagrams/data1.xml",
        "word/settings.xml",
        "docProps/app.xml",
    ];

    /// What the window shows after a file that lost `PARTS` opened in it: its name, the name Save
    /// suggests and the dialog's texts.
    fn shown(language: &str) -> (String, String, Vec<String>) {
        let mut app = WordApp::new(Session::new(wordcraft_doc::Document::new()), Services::default());
        app.ui.language = language.into();
        // A new tab of the NexusOffice window opens its file before it has drawn: the thread
        // still speaks another language than the tab's.
        crate::i18n::set_current(crate::i18n::Lang::EN);
        let lost: Vec<_> = PARTS.iter().map(|p| json!({"part": p, "state": "missing"})).collect();
        super::opened(&mut app, "file.open", "/x/hong-cong-van.docx", &json!({"repaired": true, "lost": lost}));
        let (title, save) = (app.title_stem(), app.default_save_name());
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1200.0, 900.0)).build_ui_state(
            |ui, app: &mut WordApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
        h.run_steps(3);
        let lines = h.query_all_by_label_contains("•  ").filter_map(|n| n.accesskit_node().label().or(n.accesskit_node().value())).collect();
        crate::i18n::set_current(crate::i18n::Lang::EN);
        (title, save, lines)
    }

    /// Every kind in the table has a Vietnamese row: a new one can't be added without it.
    #[test]
    fn every_kind_of_loss_has_a_translation() {
        if !crate::i18n::catalogs_embedded() {
            return;
        }
        let vi = crate::i18n::Lang::from_pref("vi");
        for (what, _) in super::KINDS {
            assert!(crate::i18n::has(vi, what), "{what:?} has no Vietnamese row");
        }
        assert_eq!(super::KINDS.len(), PARTS.len() / 2, "PARTS has two parts of every kind");
    }

    /// Every kind of loss, with its count, and the document's name are in the window's language,
    /// whatever language the thread last drew in.
    #[test]
    fn every_kind_of_loss_is_in_the_windows_language() {
        if !crate::i18n::catalogs_embedded() {
            return;
        }
        let (title, save, english) = shown("en");
        assert_eq!((title.as_str(), save.as_str()), ("hong-cong-van (Repaired)", "hong-cong-van (Repaired).docx"));
        assert_eq!(english.len(), PARTS.len() / 2, "{english:?}");
        assert!(english.iter().all(|l| l.ends_with(" (2)")), "{english:?}");
        let (title, save, vietnamese) = shown("vi");
        let left: Vec<_> = vietnamese.iter().filter(|l| english.contains(l)).collect();
        assert!(left.is_empty(), "still in English: {left:?}");
        assert_eq!(vietnamese.len(), english.len(), "{vietnamese:?}");
        assert!(vietnamese.iter().all(|l| l.ends_with(" (2)")), "{vietnamese:?}");
        assert_eq!((title.as_str(), save.as_str()), ("hong-cong-van (đã sửa)", "hong-cong-van (đã sửa).docx"));
    }
}
