//! NexusOffice: Layout › Selection Pane: the document's pictures, shapes and drawings by name. A
//! click selects one and scrolls to it; its box shows or hides it. The button only read the list,
//! so pressing it did nothing anyone could see.

use crate::WordApp;
use serde_json::{Value, json};

/// What a kind of object is called, with its place in the list.
fn name(object: &Value) -> String {
    let n = object.get("index").and_then(Value::as_u64).unwrap_or(0) + 1;
    let given = object.get("name").and_then(Value::as_str).unwrap_or("");
    let kind = match object.get("kind").and_then(Value::as_str) {
        Some("picture") if !given.starts_with("Picture ") => return given.to_string(),
        Some("picture") => crate::tl!("Picture"),
        Some("shape") if given.starts_with("TextBox") => crate::tl!("Text Box"),
        Some("shape") => crate::tl!("Shape"),
        Some("group") => crate::tl!("Drawing Canvas"),
        _ => crate::tl!("Object"),
    };
    format!("{kind} {n}")
}

/// Draws the dialog; true closes it.
pub(crate) fn ui(app: &mut WordApp, ui: &mut egui::Ui) -> bool {
    let list = app.session.run("arrange.selectionPane", &json!({})).ok();
    let objects = list.as_ref().and_then(Value::as_array).cloned().unwrap_or_default();
    ui.set_min_width(280.0);
    let selected = app.session.sel.ordered().0;
    if objects.is_empty() {
        ui.label(crate::tl!("This document has no pictures or shapes."));
    }
    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
        for object in &objects {
            let index = object.get("index").and_then(Value::as_u64).unwrap_or(0);
            let hidden = object.get("hidden").and_then(Value::as_bool).unwrap_or(false);
            let label = name(object);
            ui.horizontal(|ui| {
                let mut shown = !hidden;
                let toggle = ui.checkbox(&mut shown, "").on_hover_text(if hidden { crate::tl!("Show") } else { crate::tl!("Hide") });
                toggle.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, !hidden, &label));
                if toggle.changed() {
                    let _ = app.run("arrange.hide", json!({"index": index, "value": !shown}));
                }
                let at = object.get("pos").cloned().unwrap_or_default();
                let here = serde_json::to_value(&selected).is_ok_and(|p| p == at);
                if crate::widgets::list_row(ui, here, label.clone()).clicked() {
                    let mut end = at.clone();
                    if let Some(off) = end.get("off").and_then(Value::as_u64) {
                        // An object is one U+FFFC in the text: three bytes.
                        end["off"] = json!(off + 3);
                    }
                    let _ = app.run("select.range", json!({"anchor": at, "focus": end}));
                }
            });
        }
    });
    let mut close = false;
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        crate::rtl::button_row(ui, |ui| {
            for (label, hide) in [("Show All", false), ("Hide All", true)] {
                if ui.add_enabled(!objects.is_empty(), egui::Button::new(crate::tl!(label))).clicked() {
                    let _ = app.run("arrange.hide", json!({"value": hide}));
                }
            }
            close = ui.button(crate::tl!("Close")).clicked();
        });
    });
    close || crate::dialogs::cancel_key_pressed(ui)
}

#[cfg(test)]
mod tests {
    use crate::WordApp;
    use serde_json::json;

    #[test]
    fn the_selection_pane_opens_and_lists_what_it_can_hide() {
        let mut app = WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default());
        app.session.run("insert.textBox", &json!({"text": "một"})).unwrap();
        assert!(app.run("arrange.selectionPane", json!({})).is_ok());
        assert!(app.dialog.is_some(), "the button opens the list");
        let list = app.session.run("arrange.selectionPane", &json!({})).unwrap();
        assert_eq!(super::name(&list[0]), "Text Box 1");
    }
}
