//! NexusOffice: Review › Reviewing Pane: every tracked change with its author; a click goes to it,
//! and Accept and Reject act on it. The button only read the list, so pressing it did nothing.

use crate::WordApp;
use serde_json::{Value, json};

fn kind(change: &Value) -> &'static str {
    match change.get("kind").and_then(Value::as_str) {
        Some("insert") => crate::tl!("Inserted"),
        Some("delete") => crate::tl!("Deleted"),
        Some("moveFrom" | "moveTo") => crate::tl!("Moved"),
        _ => crate::tl!("Formatted"),
    }
}

/// `Inserted: the first words (author)`.
fn line(change: &Value) -> String {
    let text = change.get("text").and_then(Value::as_str).unwrap_or("").replace(['\n', '\r'], " ");
    let mut shown: String = text.trim().chars().take(48).collect();
    if shown.chars().count() < text.trim().chars().count() {
        shown.push('…');
    }
    let author = change.get("author").and_then(Value::as_str).unwrap_or("");
    if author.is_empty() { format!("{}: {shown}", kind(change)) } else { format!("{}: {shown} ({author})", kind(change)) }
}

/// Draws the dialog; true closes it.
pub(crate) fn ui(app: &mut WordApp, ui: &mut egui::Ui) -> bool {
    let list = app.session.run("review.changes", &json!({})).ok();
    let changes = list.as_ref().and_then(Value::as_array).cloned().unwrap_or_default();
    ui.set_min_width(420.0);
    if changes.is_empty() {
        ui.label(crate::tl!("There are no tracked changes in this document."));
    }
    let selected = app.session.sel.ordered();
    let is = |change: &Value, key: &str, pos: &wordcraft_doc::Pos| change.get(key).is_some_and(|v| serde_json::to_value(pos).is_ok_and(|p| p == *v));
    let mut on = false;
    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
        for change in &changes {
            let here = !on && is(change, "start", &selected.0) && is(change, "end", &selected.1);
            on |= here;
            if crate::widgets::list_row(ui, here, line(change)).clicked() {
                let _ = app.run("select.range", json!({"anchor": change["start"], "focus": change["end"]}));
            }
        }
    });
    let mut close = false;
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        crate::rtl::button_row(ui, |ui| {
            for (label, id) in [("Accept", "review.accept"), ("Reject", "review.reject")] {
                if ui.add_enabled(on, egui::Button::new(crate::tl!(label))).clicked() {
                    let _ = app.run(id, json!({"next": true}));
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
    fn the_reviewing_pane_opens_with_each_change_in_words() {
        let mut app = WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default());
        app.session.run("review.trackChanges", &json!({"value": true})).unwrap();
        app.session.run("text.insert", &json!({"text": "điều khoản mới"})).unwrap();
        assert!(app.run("review.changes", json!({})).is_ok());
        assert!(app.dialog.is_some(), "the button opens the list");
        let list = app.session.run("review.changes", &json!({})).unwrap();
        assert!(super::line(&list[0]).starts_with("Inserted: điều khoản mới"), "{list}");
    }
}
