//! NexusOffice: Review › Display for Review, the button's label and its four views
//! (`review.markup`; the engine side is `wordcraft_engine::cmd::nexus_review_view`).

use serde_json::json;
use wordcraft_engine::Session;

use crate::WordApp;
use crate::ribbon::mi_check;

/// The views in the order the menu lists them: `review.markup`'s value and the name.
const VIEWS: [(&str, &str); 4] = [("simple", "Simple Markup"), ("all", "All Markup"), ("noMarkup", "No Markup"), ("original", "Original")];

/// The view shown now, as the button names it.
pub(crate) fn label(s: &Session) -> &'static str {
    let now = s.review_view();
    VIEWS.iter().find(|(v, _)| *v == now).map_or("All Markup", |(_, name)| name)
}

/// The menu: the view shown now is ticked.
pub(crate) fn items(ui: &mut egui::Ui, app: &mut WordApp) {
    let now = app.session.review_view();
    for (value, name) in VIEWS {
        mi_check(ui, app, name, value == now, "review.markup", json!({"value": value}));
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable;

    use super::*;

    fn harness(a: WordApp) -> egui_kittest::Harness<'static, WordApp> {
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1760.0, 900.0)).build_ui_state(
            |ui, app: &mut WordApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            a,
        );
        h.run_steps(12);
        h
    }

    fn app(setup: impl FnOnce(&mut wordcraft_engine::Session)) -> WordApp {
        let mut s = wordcraft_engine::Session::new(wordcraft_doc::Document::default());
        setup(&mut s);
        let mut a = WordApp::new(s, crate::Services::default());
        a.wps = true;
        a.embedded = true;
        a.ui.language = "vi".into();
        a
    }

    /// Review › Display for Review: a person picks "Bản gốc" and the button names that view; the
    /// document's text is untouched.
    #[test]
    fn the_menu_changes_the_view_and_the_button_names_it() {
        let mut a = app(|s| {
            s.run("text.insert", &json!({"text": "Hợp đồng"})).unwrap();
        });
        a.ui.tab = "Review".into();
        let mut h = harness(a);
        let before = h.state().session.doc.clone();
        h.get_by_label("Hiển thị để xem lại").click();
        h.run_steps(4);
        h.get_by_label("Bản gốc").click();
        h.run_steps(4);
        assert_eq!(h.state().session.review_view(), "original");
        assert_eq!(label(&h.state().session), "Original", "the button names the view");
        assert_eq!(h.state().session.doc, before);
    }
}
