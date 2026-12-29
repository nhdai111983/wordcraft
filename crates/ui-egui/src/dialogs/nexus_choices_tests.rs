//! NexusOffice: borders are toggled by buttons that picture their side, fields are picked by
//! name, and a built-in style has one name in every dialog.

use egui::accesskit::{Role, Toggled};
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::WordApp;
use crate::dialogs::Dialog;

type App = Harness<'static, WordApp>;

fn open(name: &str) -> App {
    let doc = wordcraft_doc::Document::from_text("Kính gửi: Ban Giám đốc");
    let mut app = WordApp::new(wordcraft_engine::Session::new(doc), crate::Services::default());
    app.ui.language = "vi".into();
    let mut h = Harness::builder().with_size(vec2(1440.0, 900.0)).build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    );
    h.state_mut().run("ui.dialog", json!({"name": name})).unwrap();
    h.run_steps(4);
    h
}

fn click(h: &mut App, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).click();
    h.run_steps(3);
}

#[test]
fn each_side_of_a_border_has_a_button_beside_its_edge() {
    let mut h = open("borders");
    let rect = |h: &App, name: &str| h.get_by_role_and_label(Role::Button, name).rect();
    let [top, between, bottom, left, right] = ["Trên", "Giữa", "Dưới", "Trái", "Phải"].map(|name| rect(&h, name));
    assert!(top.bottom() < between.top() && between.bottom() < bottom.top(), "{top:?} {between:?} {bottom:?}");
    assert!(top.right() < left.left() && left.right() < right.left() && left.top() >= bottom.bottom(), "{left:?} {right:?}");
    let on = |h: &App, name: &str| h.get_by_role_and_label(Role::Button, name).accesskit_node().toggled() == Some(Toggled::True);
    assert!(!on(&h, "Dưới"));
    click(&mut h, Role::Button, "Dưới");
    assert!(on(&h, "Dưới") && !on(&h, "Trên"), "the button shows its state");
    click(&mut h, Role::Button, "OK");
    let session = &h.state().session;
    let borders = session.doc.para_at(&session.sel.focus).and_then(|p| p.props.borders.clone()).expect("borders");
    assert!(borders.bottom.is_some() && borders.top.is_none() && borders.left.is_none(), "{borders:?}");
}

#[test]
fn a_field_is_picked_by_its_name() {
    let mut h = open("field");
    let code = |h: &App| {
        let Some(Dialog::Insert(d)) = &h.state().dialog else { return String::new() };
        if let crate::dialogs_insert::InsertDialog::Field(form) = &**d { form.instruction() } else { String::new() }
    };
    assert!(code(&h).starts_with("DATE \\@ \"dd/MM/yyyy\""), "the day first: {}", code(&h));
    click(&mut h, Role::Button, "Tổng số trang");
    let Some(Dialog::Insert(d)) = &h.state().dialog else { panic!("the Field dialog") };
    let crate::dialogs_insert::InsertDialog::Field(form) = &**d else { panic!("the Field dialog") };
    assert_eq!(form.name, "NUMPAGES");
    assert!(h.query_by_role_and_label(Role::Button, "NUMPAGES").is_none(), "no codes in the list");
}

#[test]
fn a_built_in_style_has_its_gallery_name_in_every_dialog() {
    let mut h = open("organizer");
    let list = |h: &App| h.query_all_by_role(Role::Button).filter_map(|n| n.accesskit_node().label()).collect::<Vec<_>>();
    let names = list(&h);
    assert!(names.iter().any(|n| n.ends_with("Tiêu đề 1")) && !names.iter().any(|n| n.ends_with("Heading 1")), "{names:?}");
    // New Style: picked by that name, made from the style itself. (The first of the long list,
    // which is in view.)
    h = open("newStyle");
    let styles = h.state().session.doc.styles.styles.iter();
    let styles = styles.filter(|s| !s.hidden && matches!(s.kind, wordcraft_doc::StyleKind::Paragraph | wordcraft_doc::StyleKind::Character));
    let named = styles.map(|s| (crate::i18n::style_name(s), s.name.clone())).min_by_key(|(shown, _)| shown.to_lowercase());
    let (shown, name) = named.expect("a style");
    assert_ne!(shown, name, "translated");
    click(&mut h, Role::ComboBox, "Kiểu dựa trên:");
    let in_list = h.query_all_by_role_and_label(Role::Button, &shown).max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    in_list.expect("in the list").click();
    h.run_steps(3);
    click(&mut h, Role::Button, "OK");
    let styles = &h.state().session.doc.styles;
    let made = styles.styles.iter().find(|s| s.name == "Style1").expect("the new style");
    let base = made.based_on.as_deref().and_then(|id| styles.get(id)).map(|s| s.name.as_str());
    assert_eq!(base, Some(name.as_str()));
}
