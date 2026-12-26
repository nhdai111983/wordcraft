//! NexusOffice: Save when another program has changed the file since it was opened or saved here.
//! The window asks before anything is written: save under another name, overwrite, or cancel.
//! Scripts and agents ([`WordApp::execute`]) are never asked; `file.save` tells them.

use serde_json::{Value, json};
use wordcraft_engine::io::FileStamp;

use crate::dialogs::Dialog;
use crate::file_dialogs::{AfterSave, Asked};
use crate::i18n::{Lang, fmt, isolate_path, tr};
use crate::{WordApp, widgets};

/// A Save waiting for the user's answer.
#[derive(Clone, Debug)]
pub struct Waiting {
    /// `file.save`'s parameters.
    params: Value,
    /// The document being saved.
    document: u64,
    /// The file as it was when the question was asked: the version Overwrite agrees to lose.
    seen: Option<FileStamp>,
    /// The command the save was for (Close, from Save Changes), run once it is saved.
    then: Option<(String, Value)>,
}

fn refused(r: &Value) -> bool {
    r.get("saved").and_then(Value::as_bool) == Some(false) && r.get("changedOnDisk").and_then(Value::as_bool) == Some(true)
}

impl WordApp {
    /// The user's Save to the document's own file, then the command `then`'s caller held back. If
    /// another program changed the file nothing is written, the question opens, and the result is
    /// `{"pending": "fileChanged"}`.
    pub(crate) fn save_or_ask(&mut self, params: Value, then: Option<(String, Value)>) -> Result<Value, String> {
        let mut asked = if params.is_object() { params.clone() } else { json!({}) };
        asked["whenChanged"] = json!("refuse");
        let r = self.execute("file.save", asked)?;
        if !refused(&r) {
            return Ok(r);
        }
        let seen = self.session.path.as_deref().and_then(wordcraft_engine::io::file_version);
        let waiting = Waiting { params, document: self.session.document_id(), seen, then };
        self.ui.backstage = false;
        self.dialog = Some(Dialog::FileChanged { name: self.prompt_name(), waiting });
        Ok(json!({"pending": "fileChanged"}))
    }

    /// `ui.fileChanged`: the answer to the question.
    pub(crate) fn answer_file_changed(&mut self, answer: &str) -> Result<Value, String> {
        if !matches!(answer, "saveAs" | "overwrite" | "cancel") {
            return Err("`answer` must be saveAs, overwrite or cancel".into());
        }
        let Some(Dialog::FileChanged { waiting, .. }) = self.dialog.take_if(|d| matches!(d, Dialog::FileChanged { .. })) else {
            return Err("no question about a changed file is open".into());
        };
        let Waiting { params, document, seen, then } = waiting;
        if document != self.session.document_id() {
            return Err("the document the prompt asked about has been replaced".into());
        }
        match answer {
            "saveAs" => {
                let after = match then {
                    Some((then, params)) => AfterSave::Continue { then, params, document },
                    None => AfterSave::Nothing,
                };
                let name = self.own_copy_name();
                match self.save_as_named(name, after) {
                    Asked::Done(r) => r,
                    Asked::Pending => Ok(json!({"pending": "saveAs"})),
                    Asked::Busy => Ok(json!({"done": false})),
                }
            }
            "overwrite" => {
                // The version the user saw is the one this save may replace; a newer one is asked
                // about again. Until it is replaced, AutoSave still sees the file as changed.
                let before = std::mem::replace(&mut self.session.disk_stamp, seen);
                let r = self.save_or_ask(params, then.clone());
                let saved = r.as_ref().is_ok_and(|v| v.get("saved").and_then(Value::as_bool) == Some(true));
                if !saved {
                    self.session.disk_stamp = before;
                }
                let Some((then, params)) = then else { return r };
                match r {
                    Err(e) => Err(self.save_failed(&e, then, params, document)),
                    Ok(v) if !saved => Ok(v),
                    Ok(_) if !self.safely_saved(saved) => Ok(json!({"done": false})),
                    Ok(_) => self.execute_held_back(&then, params).map(|r| json!({"done": true, "result": r})),
                }
            }
            _ => Ok(json!({"done": false})),
        }
    }

    /// The name suggested for saving beside the changed file, never the file's own.
    fn own_copy_name(&self) -> String {
        let name = self.default_save_name();
        let (stem, ext) = name.rsplit_once('.').unwrap_or((&name, "docx"));
        let copy = fmt(tr(Lang::from_pref(&self.ui.language), "{name} (my copy)"), &[("name", stem)]);
        format!("{copy}.{ext}")
    }
}

/// What the dialog asks, for the screen and for screen readers.
pub(crate) fn question(name: &str) -> String {
    fmt(tl!("“{name}” was changed by another program after you opened it."), &[("name", &isolate_path(name))])
}

/// The dialog's body. Returns true to close.
pub(crate) fn body(app: &mut WordApp, ui: &mut egui::Ui, d: &Dialog) -> bool {
    let Dialog::FileChanged { name, .. } = d else { return false };
    ui.set_max_width(440.0);
    ui.add(egui::Label::new(egui::RichText::new(question(name)).font(crate::theme::semibold(14.0))).wrap());
    ui.add(egui::Label::new(tl!("Overwriting it loses those changes.")).wrap());
    // Drawn from the far corner inwards.
    let buttons = crate::dialogs::button_row(ui, |ui| {
        [
            (ui.add(widgets::dialog_button(tl!("Cancel"))), "cancel"),
            (ui.add(widgets::dialog_button(tl!("Overwrite"))), "overwrite"),
            (ui.add(widgets::primary_button(ui, tl!("Save under Another Name…"))), "saveAs"),
        ]
    });
    // The keyboard starts on the answer that loses nothing, whatever had it before.
    if !buttons.iter().any(|(b, _)| b.has_focus())
        && let Some((save_as, _)) = buttons.last()
    {
        save_as.request_focus();
    }
    let answer =
        if crate::dialogs::cancel_key_pressed(ui) { Some("cancel") } else { buttons.iter().find(|(b, _)| b.clicked()).map(|(_, answer)| *answer) };
    let Some(answer) = answer else { return false };
    // `ui.fileChanged` reads the question from `app.dialog`, which `show` has taken out.
    app.dialog = Some(d.clone());
    let _ = app.run("ui.fileChanged", json!({"answer": answer}));
    true
}
