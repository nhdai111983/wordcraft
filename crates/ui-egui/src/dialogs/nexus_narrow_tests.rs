//! NexusOffice: every dialog stays inside a narrow window (a phone), and what doesn't fit scrolls.

use egui::accesskit::Role;
use egui::{Id, Rect, Vec2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::WordApp;
use crate::dialogs::Dialog;

type App = Harness<'static, WordApp>;

/// Every name `ui.dialog` opens without a selection of its own kind.
const NAMES: &[&str] = &[
    "font",
    "paragraph",
    "asianTypography",
    "tabs",
    "borders",
    "pageBorders",
    "shading",
    "find",
    "replace",
    "goto",
    "insertTable",
    "pageSetup",
    "link",
    "bookmark",
    "wordCount",
    "zoom",
    "watermark",
    "phonetic",
    "newStyle",
    "manageStyles",
    "newTableStyle",
    "commands",
    "macros",
    "icons",
    "enclose",
    "pasteSpecial",
    "renameDocument",
    "about",
    "contributors",
    "models",
    "languageData",
    "recipientList",
    "newRecipientList",
    "insertMergeField",
    "findRecipient",
    "mergeRecords",
    "printRecords",
    "fieldCode",
    "encryptPassword",
    "ruleIf",
    "ruleSkipIf",
    "matchFields",
    "checkErrors",
    "defineList",
    "trackChangesOptions",
    "customizeKeyboard",
    "customizeRibbon",
    "customizeQuickAccess",
    "noteOptions",
    "templates",
    "organizer",
    "customProperties",
    "dateTime",
    "columns",
    "symbol",
    "specialCharacters",
    "field",
    "insertSmartArt",
    "insertChart",
    "defineBullet",
    "dropCap",
    "numberingValue",
    "lineNumbers",
    "hyphenation",
    "manualHyphenation",
    "language",
    "envelopes",
    "labels",
    "tableFormula",
    "paraSort",
    "textToTable",
    "pageNumbers",
    "compare",
    "autoCorrect",
    "restrictEditing",
    "caption",
    "crossReference",
    "index",
    "markEntry",
    "toc",
    "tableOfFigures",
    "sourceManager",
    "createSource",
];

fn harness(language: &str, size: Vec2) -> App {
    let mut app =
        WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::from_text("Kính gửi: Ban Giám đốc")), crate::Services::default());
    app.ui.language = language.into();
    Harness::builder().with_size(size).build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    )
}

/// The one window over the page.
fn window(h: &App) -> Option<Rect> {
    h.query_all_by_role(Role::Window).chain(h.query_all_by_role(Role::Dialog)).map(|n| n.rect()).next()
}

/// `inner` is inside a window `size` big, clear of its edges.
fn fits(size: Vec2, inner: Rect) -> bool {
    Rect::from_min_size(egui::Pos2::ZERO, size).shrink(4.0).contains_rect(inner)
}

/// `at` is between the left and right sides of `window`.
fn between_sides(window: Rect, at: Rect) -> bool {
    at.left() >= window.left() && at.right() <= window.right()
}

#[test]
fn every_dialog_fits_a_phone() {
    let mut out = Vec::new();
    for size in [vec2(360.0, 780.0), vec2(390.0, 844.0), vec2(480.0, 500.0)] {
        for language in ["vi", "en"] {
            let mut h = harness(language, size);
            let mut opened = 0;
            for name in NAMES {
                h.state_mut().dialog = None;
                h.run_steps(1);
                h.state_mut().run("ui.dialog", json!({"name": name})).unwrap();
                h.run_steps(5);
                if h.state().dialog.is_none() {
                    continue;
                }
                opened += 1;
                let rect = window(&h).unwrap_or_else(|| panic!("{name} shows no window"));
                if !fits(size, rect) {
                    out.push(format!("{name} ({language}, {}): {rect:?}", size.x));
                }
            }
            assert!(opened * 10 >= NAMES.len() * 9, "only {opened} dialogs opened");
        }
    }
    assert!(out.is_empty(), "{} outside the window:\n{}", out.len(), out.join("\n"));
}

/// The Colors dialog and our own file browser are windows of their own.
#[test]
fn colors_and_the_file_browser_fit_a_phone() {
    for size in [vec2(360.0, 780.0), vec2(390.0, 844.0), vec2(480.0, 400.0)] {
        for tab in ["standard", "custom"] {
            let mut h = harness("vi", size);
            h.state_mut().run("ui.dialog", json!({"name": "colors", "tab": tab})).unwrap();
            h.run_steps(5);
            let rect = h.ctx.memory(|m| m.area_rect(Id::unique("wordcraft.colorsDialog"))).unwrap();
            assert!(fits(size, rect), "Colors ({tab}) in {size:?}: {rect:?}");
        }
        let mut h = harness("vi", size);
        h.state_mut().show_file_browser(
            crate::file_dialogs::FileDialogRequest::Open { purpose: "document".into() },
            crate::file_dialogs::AfterPick::InsertFile,
            true,
        );
        h.run_steps(5);
        let rect = h.ctx.memory(|m| m.area_rect(Id::unique("builtin_file_browser"))).unwrap();
        assert!(fits(size, rect), "the file browser in {size:?}: {rect:?}");
    }
}

fn missing_fonts(h: &mut App) {
    let fonts = ["Aptos", "Aptos Display", "Aptos Narrow", "Aptos Serif"]
        .iter()
        .enumerate()
        .map(|(i, font)| crate::font_download::Row {
            font: (*font).into(),
            shown_as: vec!["Liberation Sans".into(), "Noto Sans".into()],
            download: "Aptos".into(),
            publisher: "Microsoft".into(),
            url: format!("https://example.com/{}", i / 3),
            restricted: i == 3,
        })
        .collect();
    h.state_mut().dialog = Some(Dialog::FontDownload { fonts, dont_show: false });
    h.run_steps(5);
}

/// Every line of text in `shape` and where it is drawn.
fn texts(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Text(t) => out.push((t.galley.text().to_string(), t.galley.rect.translate(t.pos.to_vec2()))),
        egui::Shape::Vec(v) => v.iter().for_each(|s| texts(s, out)),
        _ => {}
    }
}

/// Nothing in the missing-fonts dialog runs past its sides: its text wraps and its buttons, the
/// check box and the title's close box are all inside.
#[test]
fn the_missing_fonts_dialog_wraps_in_a_narrow_window() {
    for size in [vec2(360.0, 780.0), vec2(390.0, 844.0), vec2(430.0, 932.0), vec2(480.0, 854.0)] {
        for language in ["vi", "en"] {
            let mut h = harness(language, size);
            h.run_steps(2);
            let before: Vec<String> = lines(&h).into_iter().map(|(t, _)| t).collect();
            missing_fonts(&mut h);
            let rect = window(&h).unwrap();
            assert!(fits(size, rect), "{language} {size:?}: {rect:?}");
            let own: Vec<_> = lines(&h).into_iter().filter(|(t, _)| !before.contains(t)).collect();
            assert!(own.len() >= 10, "{own:?}");
            for (text, at) in own {
                assert!(between_sides(rect, at), "{language} {size:?}: {text:?} at {at:?} runs out of {rect:?}");
            }
            let dialog = h.query_all_by_role(Role::Window).next().unwrap();
            let controls: Vec<Rect> = dialog
                .children_recursive()
                .filter(|n| matches!(n.accesskit_node().role(), Role::Button | Role::CheckBox))
                .map(|n| n.rect())
                .collect();
            assert!(controls.len() >= 5, "two downloads, Add Font, the check box and Close: {controls:?}");
            for at in controls {
                assert!(between_sides(rect, at), "{language} {size:?}: {at:?} runs out of {rect:?}");
            }
        }
    }
}

fn lines(h: &App) -> Vec<(String, Rect)> {
    let mut out = Vec::new();
    for s in &h.output().shapes {
        texts(&s.shape, &mut out);
    }
    out
}

/// Scrolls the dialog's button `label` into view and says where it is then. The title's close box
/// comes last in the dialog, after its own buttons.
fn scrolled_to(h: &mut App, label: &str) -> Rect {
    let find = |h: &App, scroll: bool| {
        let dialog = h.query_all_by_role(Role::Window).next().unwrap();
        let button = dialog.query_all_by_role_and_label(Role::Button, label).next().unwrap_or_else(|| panic!("no {label}"));
        if scroll {
            button.scroll_to_me();
        }
        button.rect()
    };
    find(h, true);
    h.run_steps(60);
    find(h, false)
}

/// A window too short for the dialog as well: Close is in sight, and the rest scrolls into it.
#[test]
fn the_missing_fonts_dialog_scrolls_in_a_short_window() {
    let size = vec2(390.0, 420.0);
    let mut h = harness("en", size);
    missing_fonts(&mut h);
    let rect = window(&h).unwrap();
    assert!(fits(size, rect), "{rect:?}");
    for label in ["Close", "Add Font…", "Download"] {
        let at = scrolled_to(&mut h, label);
        assert!(rect.contains_rect(at), "{label} at {at:?} in {rect:?}");
    }
}

/// A dialog laid out for a wide window keeps its layout and scrolls sideways to its buttons.
#[test]
fn a_wide_dialogs_buttons_scroll_into_a_narrow_window() {
    let mut h = harness("en", vec2(390.0, 844.0));
    h.state_mut().run("ui.dialog", json!({"name": "customizeRibbon"})).unwrap();
    h.run_steps(5);
    let rect = window(&h).unwrap();
    assert!(fits(vec2(390.0, 844.0), rect), "{rect:?}");
    for label in ["New Tab", "Add >>", "<< Remove", "Reset…"] {
        let at = scrolled_to(&mut h, label);
        assert!(rect.contains_rect(at), "{label} at {at:?} in {rect:?}");
    }
}
