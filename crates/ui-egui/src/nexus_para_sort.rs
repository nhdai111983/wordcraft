//! NexusOffice: Home › Sort's dialog for paragraphs. The button sorted at once, so with one
//! paragraph selected it did nothing anyone could see; Word asks for the order first.

use crate::WordApp;
use serde::Serialize;
use serde_json::json;

/// The dialog's fields, and how many paragraphs OK puts in order.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParaSortForm {
    pub descending: bool,
    pub case_sensitive: bool,
    pub paragraphs: usize,
}

impl ParaSortForm {
    pub fn read(app: &WordApp) -> ParaSortForm {
        let (first, last) = wordcraft_engine::cmd::para::sort_range(&app.session);
        ParaSortForm { descending: false, case_sensitive: false, paragraphs: last.saturating_sub(first) + 1 }
    }

    /// Draws the dialog; true closes it.
    pub(crate) fn ui(&mut self, app: &mut WordApp, ui: &mut egui::Ui) -> bool {
        crate::widgets::section(ui, crate::tl!("Sort by"), |ui| {
            ui.radio_value(&mut self.descending, false, crate::tl!("Ascending"));
            ui.radio_value(&mut self.descending, true, crate::tl!("Descending"));
        });
        ui.checkbox(&mut self.case_sensitive, crate::tl!("Match case"));
        ui.weak(crate::i18n::fmt(crate::tl!("Paragraphs to sort: {n}"), &[("n", &self.paragraphs.to_string())]));
        let (ok, cancel) = crate::dialogs_layout::buttons(ui, "OK", self.paragraphs > 1);
        if ok {
            let mut params = json!({"descending": self.descending, "caseSensitive": self.case_sensitive, "list": true});
            if let Some(lang) = wordcraft_engine::nexus_vi::sort_lang(&app.session.doc) {
                params["lang"] = json!(lang);
            }
            return app.run("para.sort", params).is_ok();
        }
        cancel
    }
}

#[cfg(test)]
mod tests {
    use crate::WordApp;
    use serde_json::json;

    #[test]
    fn sort_with_the_caret_in_a_list_asks_first_then_sorts_the_whole_list() {
        let mut app = WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default());
        let _ = app.session.run("document.setText", &json!({"text": "Trên\nBình\nẤn\nAn"}));
        let texts = |app: &WordApp| app.session.doc.body.iter().filter_map(|b| b.as_para().map(|p| p.plain_text())).collect::<Vec<_>>();
        let before = texts(&app);
        assert!(app.run("para.sort", json!({})).is_ok());
        assert_eq!(texts(&app), before, "the dialog asks first");
        assert!(app.dialog.is_some(), "Sort opens its dialog");
        assert!(app.run("para.sort", json!({"descending": false, "list": true})).is_ok());
        assert_eq!(texts(&app), ["An", "Ấn", "Bình", "Trên"]);
    }
}
