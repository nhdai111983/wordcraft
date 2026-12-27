//! NexusOffice: a dialog's fields line up, its text sits in the middle of its fields, and its last
//! row ends with the main button in the far corner, whatever the interface language says in them.

use egui::accesskit::Role;
use egui::{Rect, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::WordApp;
use crate::theme::{CONTROL_H, Tokens};

type App = Harness<'static, WordApp>;

fn harness(language: &str) -> App {
    let mut app =
        WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::from_text("Kính gửi: Ban Giám đốc")), crate::Services::default());
    app.ui.language = language.into();
    Harness::builder().with_size(vec2(1440.0, 900.0)).build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    )
}

fn open(h: &mut App, name: &str) {
    h.state_mut().run("ui.dialog", json!({"name": name})).unwrap();
    h.run_steps(4);
}

fn window(h: &App, title: &str) -> Rect {
    h.ctx.memory(|m| m.area_rect(egui::Id::unique(("dialog", title)))).expect("the dialog is open")
}

/// The rows of a form: each field is centred on its label, and all start and end at the same edges.
fn assert_lined_up(what: &str, rows: &[(Rect, Rect)]) {
    let first = rows[0].1;
    for (label, field) in rows {
        assert!((label.center().y - field.center().y).abs() <= 1.0, "{what}: label {label:?} beside field {field:?}");
        assert!((field.left() - first.left()).abs() <= 1.0, "{what}: left edges {field:?} and {first:?}");
        assert!((field.right() - first.right()).abs() <= 1.0, "{what}: right edges {field:?} and {first:?}");
        assert!(field.height() >= CONTROL_H - 0.5, "{what}: a field {} high", field.height());
        assert!(label.right() <= field.left(), "{what}: label {label:?} runs into {field:?}");
    }
}

/// A field and the label that names it.
fn row(h: &App, role: Role, label: &str) -> (Rect, Rect) {
    (h.get_by_role_and_label(Role::Label, label).rect(), h.get_by_role_and_label(role, label).rect())
}

#[test]
fn the_fields_of_a_dialog_start_and_end_at_the_same_edges() {
    for (name, title, role, labels) in [
        ("replace", "Find and Replace", Role::TextInput, ["Find what:", "Replace with:"]),
        ("link", "Insert Hyperlink", Role::TextInput, ["Text to display:", "Address:"]),
        ("crossReference", "Cross-reference", Role::ComboBox, ["Reference type:", "Insert reference to:"]),
    ] {
        let mut h = harness("en");
        open(&mut h, name);
        let rows = labels.map(|l| row(&h, role, l));
        assert_lined_up(name, &rows);
        let window = window(&h, title);
        assert!(rows[0].0.left() - window.left() >= 12.0, "{name}: room before the labels in {window:?}");
        assert!((window.right() - rows[0].1.right() - 13.0).abs() <= 1.5, "{name}: the fields reach the margin of {window:?}: {:?}", rows[0].1);
    }
}

/// The Font dialog mixes a font list, a text box, a colour button and a number box.
#[test]
fn the_font_dialogs_fields_are_one_column() {
    let mut h = harness("en");
    open(&mut h, "font");
    let size = h.get_by_role_and_label(Role::TextInput, "Size:").rect();
    let spacing = h.get_by_role_and_label(Role::SpinButton, "Spacing (pt):").rect();
    let dialog = window(&h, "Font");
    let font = h.get_all_by_role_and_label(Role::TextInput, "Font").map(|n| n.rect()).find(|r| dialog.contains(r.center())).expect("the font box");
    let arrow = h.get_all_by_role_and_label(Role::Button, "Font options").map(|n| n.rect()).find(|r| dialog.contains(r.center())).expect("its arrow");
    let color = h.get_by_role_and_label(Role::Button, "Automatic").rect();
    assert_lined_up("size and spacing", &[row(&h, Role::TextInput, "Size:"), row(&h, Role::SpinButton, "Spacing (pt):")]);
    assert!((font.left() - size.left()).abs() <= 1.0 && (arrow.right() - size.right()).abs() <= 1.0, "font {font:?}…{arrow:?}, size {size:?}");
    assert!((color.right() - spacing.right()).abs() <= 1.0, "colour {color:?}, spacing {spacing:?}");
    for r in [font, arrow, color] {
        assert!((r.height() - size.height()).abs() <= 1.0, "one height: {r:?} and {size:?}");
    }
}

/// A capital with two marks and letters with descenders sit in the middle of the field and clear
/// its outline.
#[test]
fn text_is_centred_in_its_field() {
    const TEXT: &str = "Ấn Quỵ gy";
    let mut h = harness("en");
    open(&mut h, "replace");
    if let Some(crate::dialogs::Dialog::Find { query, .. }) = h.state_mut().dialog.as_mut() {
        *query = TEXT.into();
    }
    h.run_steps(2);
    let field = h.get_by_role_and_label(Role::TextInput, "Find what:").rect();
    let mut drawn = Vec::new();
    for s in &h.output().shapes {
        texts(&s.shape, &mut drawn);
    }
    let line = drawn.iter().find(|(t, r)| t == TEXT && field.contains(r.center())).expect("the text is drawn").1;
    assert!((line.center().y - field.center().y).abs() <= 1.0, "text {line:?} in {field:?}");
    assert!(line.top() >= field.top() + 1.0 && line.bottom() <= field.bottom() - 1.0, "text {line:?} clears {field:?}");
}

/// Every line of text in `shape` and where it is drawn.
fn texts(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Text(t) => out.push((t.galley.text().to_string(), t.galley.rect.translate(t.pos.to_vec2()))),
        egui::Shape::Vec(v) => v.iter().for_each(|s| texts(s, out)),
        _ => {}
    }
}

/// OK, then Cancel, one group in the middle of the dialog, both easy to hit, with the dialog's margin
/// under them; so also in Vietnamese, where the words are other lengths.
#[test]
fn the_buttons_stand_in_the_middle_with_the_main_one_first() {
    for language in ["en", "vi"] {
        for (name, title, ok) in [("font", "Font", "OK"), ("link", "Insert Hyperlink", "OK"), ("pageSetup", "Page Setup", "OK")] {
            let mut h = harness(language);
            open(&mut h, name);
            let dialog = window(&h, title);
            let cancel = if language == "vi" && crate::i18n::catalogs_embedded() { "Hủy" } else { "Cancel" };
            let (ok, cancel) = (h.get_by_role_and_label(Role::Button, ok).rect(), h.get_by_role_and_label(Role::Button, cancel).rect());
            assert!(ok.right() < cancel.left(), "{name} {language}: cancel {cancel:?}, ok {ok:?}");
            assert!((cancel.center().y - ok.center().y).abs() <= 1.0, "{name} {language}: one row");
            assert!(ok.width() >= 72.0 && cancel.width() >= 72.0, "{name} {language}: ok {ok:?}, cancel {cancel:?}");
            let off = ok.union(cancel).center().x - dialog.center().x;
            assert!(off.abs() <= 1.0, "{name} {language}: {off} from the middle of {dialog:?}");
            let room = dialog.bottom() - ok.bottom();
            assert!((12.0..=15.0).contains(&room), "{name} {language}: {room} under {ok:?} in {dialog:?}");
        }
    }
}

/// In the dark theme a field is the night blue of the surfaces around it, not a neutral grey.
#[test]
fn dark_fields_keep_the_hue_of_the_dialog() {
    let t = Tokens::dark();
    let blue = |c: egui::Color32| i32::from(c.b()) - i32::from(c.r());
    assert!(blue(t.menu) > 0 && blue(t.input) > 0 && blue(t.input_border) > 0, "input {:?} in {:?}", t.input, t.menu);
    assert_ne!(t.input, t.menu, "a field shows on the dialog");
}

/// A message in the status bar is level with the page number beside it.
#[test]
fn the_status_message_is_level_with_the_other_items() {
    let mut h = harness("en");
    h.run_steps(3);
    h.state_mut().status_error("No matches found");
    h.run_steps(3);
    let message = h.ctx.read_response(crate::chrome::status_message_id()).expect("the message is shown").rect;
    let page = h.get_by_role_and_label(Role::Button, "Page 1 of 1").rect();
    assert!((message.center().y - page.center().y).abs() <= 1.0, "message {message:?}, page {page:?}");
}

/// File › Print: saving in another format is a group of its own under the print settings.
#[test]
fn saving_a_copy_is_its_own_group_on_the_print_page() {
    let mut h = harness("en");
    h.state_mut().ui.backstage = true;
    h.state_mut().ui.backstage_page = "print".into();
    h.run_steps(4);
    let heading = h.get_by_role_and_label(Role::Label, "Save a Copy").rect();
    let settings = h.get_by_label("1 of 1 pages will print").rect();
    let pdf = h.get_by_label("PDF document (*.pdf)").rect();
    assert!(settings.bottom() + 16.0 <= heading.top() && heading.bottom() < pdf.top(), "{settings:?} {heading:?} {pdf:?}");
}

#[test]
fn the_find_count_and_no_scaling_are_vietnamese() {
    // A build without craft-i18n is English only.
    if !crate::i18n::catalogs_embedded() {
        return;
    }
    let before = crate::i18n::current();
    let vi = crate::i18n::Lang::from_pref("vi");
    crate::i18n::set_current(vi);
    let counts = [0, 1, 5].map(|n| craft_i18n::strip_isolates(&crate::i18n::tn(n, "{n} result", "{n} results")).to_string());
    let paper = tl!("No Scaling").to_string();
    crate::i18n::set_current(before);
    assert_eq!(counts, ["0 kết quả", "1 kết quả", "5 kết quả"]);
    assert_eq!(paper, "Không co giãn");
}
