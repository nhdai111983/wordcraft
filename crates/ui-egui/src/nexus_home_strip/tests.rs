use egui::accesskit::Role;
use egui::{Rect, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use super::{LEAST_STYLES, Step, Widths, plan};
use crate::WordApp;

/// The groups step back in order, the gallery never has less than its least, and more room never
/// takes anything away.
#[test]
fn the_rarer_groups_step_back_in_order_before_the_gallery_goes() {
    let w = Widths { fixed: 800.0, tools: [130.0, 36.0], editing: [180.0, 140.0], tail: 90.0, gallery: [230.0, 404.0], around: 30.0 };
    let mut last: Option<(Step, f32)> = None;
    let mut steps = Vec::new();
    for room in 1100..2000 {
        let now = plan(&w, room as f32, 30.0);
        if let Some((step, gallery)) = now {
            assert!((230.0..=404.0).contains(&gallery), "{room}: {gallery}");
            assert!(last.is_none_or(|(before, _)| step <= before), "{room}: {step:?} after {last:?}");
            if steps.last() != Some(&step) {
                steps.push(step);
            }
        } else {
            assert!(last.is_none(), "{room}: planned at a smaller width");
        }
        last = now;
    }
    assert_eq!(steps, [Step::SmallTools, Step::SmallEditing, Step::VoiceInMenu, Step::Whole]);
    assert_eq!(plan(&w, 1900.0, 30.0), Some((Step::Whole, 404.0)));
}

fn harness(width: f32, lang: &str, in_table: bool) -> Harness<'static, WordApp> {
    let mut a = WordApp::new(wordcraft_engine::Session::new(wordcraft_engine::sample::sample_document()), crate::Services::default());
    (a.wps, a.embedded) = (true, true);
    a.ui.language = lang.into();
    if in_table {
        a.run("file.new", serde_json::json!({"template": "vi.congvan"})).unwrap();
    }
    let mut h = Harness::builder().with_size(vec2(width, 768.0)).build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        a,
    );
    h.run_steps(20);
    h
}

/// The style samples on the strip, whole and side by side.
fn samples(h: &Harness<'static, WordApp>) -> Vec<Rect> {
    let names: Vec<String> = h.state().session.doc.styles.gallery().iter().map(|s| crate::i18n::style_name(s)).collect();
    let mut out: Vec<Rect> = names
        .iter()
        .flat_map(|n| h.query_all_by_role_and_label(Role::Button, n).map(|n| n.rect()))
        .filter(|r| r.bottom() < 160.0 && r.height() > 30.0)
        .collect();
    out.sort_by(|a, b| a.left().total_cmp(&b.left()));
    out
}

/// On a laptop, in both languages, with a table's tabs too: three samples and the expander, with
/// every group before Voice still on the strip.
#[test]
fn a_laptop_shows_three_styles_and_the_expander() {
    for (lang, in_table) in [("vi", false), ("vi", true), ("en", false), ("en", true)] {
        let h = harness(1366.0, lang, in_table);
        let shown = samples(&h);
        assert!(shown.len() >= LEAST_STYLES, "{lang}, in a table {in_table}: {} samples", shown.len());
        assert!(shown.windows(2).all(|w| w[0].right() <= w[1].left()), "{shown:?}");
        let label = |en: &str| crate::i18n::Lang::from_code(lang).map_or(en.to_owned(), |l| crate::i18n::tr(l, en).to_owned());
        for name in ["Styles Pane", "Paragraph Tools", "Find and Replace", "Select"] {
            let name = label(name);
            let there = h.query_all_by_label(&name).any(|n| n.rect().bottom() < 160.0 && n.rect().right() < 1360.0);
            assert!(there, "{lang}: {name} is on the strip");
        }
    }
}

/// A wide window has all of it as before; the choice stands still from frame to frame at any width.
#[test]
fn a_wide_strip_is_whole_and_every_width_settles() {
    let h = harness(1920.0, "vi", false);
    let name = |en: &str| crate::i18n::Lang::from_code("vi").map_or(en.to_owned(), |l| crate::i18n::tr(l, en).to_owned());
    assert!(samples(&h).len() > LEAST_STYLES);
    assert!(h.query_all_by_label(&name("Dictate")).any(|n| n.rect().bottom() < 160.0), "Voice is on the strip");
    for width in [900.0, 1100.0, 1200.0, 1300.0, 1400.0, 1500.0, 1600.0, 1750.0] {
        let mut h = harness(width, "vi", false);
        let before = samples(&h);
        for _ in 0..4 {
            h.run_steps(1);
            assert_eq!(samples(&h), before, "{width}");
        }
    }
}
