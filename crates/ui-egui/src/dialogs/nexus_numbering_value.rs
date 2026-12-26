//! NexusOffice: Home › Numbering › Set Numbering Value…: the number the caret's list item takes, or
//! a list that goes on from the one above it. It ends in one command (`para.setNumberingValue` or
//! `para.continueNumbering`), so agents get the same result without the dialog.

use egui::Ui;
use serde::Serialize;
use serde_json::json;

use crate::WordApp;

/// The largest value `para.setNumberingValue` takes.
const MAX: u32 = 100_000;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NumberingValueForm {
    /// Go on from the list above instead of starting one at `value`.
    pub go_on: bool,
    pub value: u32,
    /// Whether there is a list above to go on from.
    pub can_go_on: bool,
}

impl NumberingValueForm {
    /// From the caret's list item; `None` outside a numbered list.
    pub fn read(app: &WordApp) -> Option<Self> {
        let (value, can_go_on) = wordcraft_engine::cmd::nexus_numbering::state(&app.session)?;
        Some(NumberingValueForm { go_on: false, value, can_go_on })
    }
}

/// The Numbering menu's and the context menu's items, greyed out outside a numbered list.
pub(crate) fn menu_items(ui: &mut Ui, app: &mut WordApp) {
    crate::ribbon::mi(ui, app, "Continue Numbering", "para.continueNumbering", json!({}));
    let on = wordcraft_engine::cmd::nexus_numbering::state(&app.session).is_some();
    ui.add_enabled_ui(on, |ui| crate::ribbon::mi(ui, app, "Set Numbering Value…", "ui.dialog", json!({"name": "numberingValue"})));
}

/// Draws the dialog; returns true to close it.
pub(crate) fn body(app: &mut WordApp, ui: &mut Ui, f: &mut NumberingValueForm) -> bool {
    ui.radio_value(&mut f.go_on, false, tl!("Start new list"));
    ui.add_enabled_ui(f.can_go_on, |ui| ui.radio_value(&mut f.go_on, true, tl!("Continue from previous list")));
    ui.add_space(8.0);
    ui.add_enabled_ui(!f.go_on, |ui| {
        ui.horizontal(|ui| {
            let label = ui.label(tl!("Set value to:"));
            ui.add(egui::DragValue::new(&mut f.value).range(0..=MAX)).labelled_by(label.id);
        });
    });
    let (ok, cancel) = crate::dialogs_insert::buttons(ui, "OK", "Cancel", true);
    if ok {
        let _ = if f.go_on { app.run("para.continueNumbering", json!({})) } else { app.run("para.setNumberingValue", json!({"value": f.value})) };
    }
    ok || cancel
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

    /// Set Numbering Value: the dialog opens on the caret's own number, and OK renumbers from the
    /// one typed.
    #[test]
    fn ok_renumbers_the_list_from_the_value_typed() {
        let a = app(|s| {
            s.run("text.insert", &json!({"text": "Điều khoản"})).unwrap();
            s.run("para.numbering", &json!({})).unwrap();
        });
        let mut h = harness(a);
        h.state_mut().run("ui.dialog", json!({"name": "numberingValue"})).unwrap();
        h.run_steps(4);
        let form = NumberingValueForm::read(h.state()).unwrap();
        assert_eq!((form.value, form.can_go_on), (1, false));
        let field = h.get_by_role(egui::accesskit::Role::SpinButton);
        field.focus();
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.event(egui::Event::Text("7".into()));
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        if let Some(ok) = h.query_by_label("OK") {
            ok.click();
        }
        h.run_steps(4);
        assert_eq!(NumberingValueForm::read(h.state()).unwrap().value, 7);
    }
}
