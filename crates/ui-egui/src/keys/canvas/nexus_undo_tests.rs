//! NexusOffice: what a Vietnamese keyboard sends the window, and what Undo makes of it.

use super::*;

/// Keys as the system delivers them: text, and Backspace as a key press.
#[test]
fn a_syllable_mended_by_the_keyboard_is_undone_with_the_typing() {
    let ctx = egui::Context::default();
    let mut app = WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default());
    let key = |pressed| egui::Event::Key { key: Key::Backspace, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    let text = |app: &WordApp| app.session.doc.plain_text(wordcraft_doc::StoryRef::Body).trim_end_matches('\n').to_owned();
    for act in ["V", "i", "e", "<", "ê", "t", "<", "<", "ệt"] {
        let events = if act == "<" { vec![key(true), key(false)] } else { vec![egui::Event::Text(act.into())] };
        ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| canvas_events(&mut app, ui.ctx())).drop_without_applying_deltas();
    }
    assert_eq!(text(&app), "Việt");
    assert_eq!(app.session.undo_depth(), 1);
    app.run("edit.undo", json!({})).unwrap();
    assert_eq!(text(&app), "");
    app.run("edit.redo", json!({})).unwrap();
    assert_eq!(text(&app), "Việt");
}
