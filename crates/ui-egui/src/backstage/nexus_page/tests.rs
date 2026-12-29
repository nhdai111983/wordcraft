use egui::accesskit::Role;
use egui::{Rect, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::CATALOG;
use crate::WordApp;

type App = Harness<'static, WordApp>;

fn harness(language: &str, page: &str, w: f32, h: f32) -> App {
    let mut a = WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default());
    a.ui.language = language.into();
    (a.wps, a.embedded) = (true, true);
    a.ui.recent = (1..=6).map(|i| format!("/home/me/Bao cao {i}.docx")).collect();
    a.run("ui.backstage", json!({"value": true, "page": page})).unwrap();
    let mut h = Harness::builder().with_size(vec2(w, h)).build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        a,
    );
    h.run_steps(4);
    h
}

fn button(h: &App, label: &str) -> Option<Rect> {
    h.query_all_by_role_and_label(Role::Button, label).map(|n| n.rect()).next()
}

/// One row of tiles, the Vietnamese office documents right after the blank one, and the recent
/// documents in sight.
#[test]
fn home_shows_one_row_of_tiles_and_recent_documents_in_sight() {
    for (w, height) in [(900.0, 700.0), (1100.0, 700.0), (1366.0, 726.0), (1920.0, 1000.0)] {
        let h = harness("vi", "home", w, height);
        let tiles: Vec<Rect> = CATALOG.iter().map_while(|t| button(&h, t.name)).collect();
        assert!(tiles.len() >= 2, "{w}: {} tiles", tiles.len());
        for t in &tiles {
            assert!((t.top() - tiles[0].top()).abs() < 0.5 && t.right() <= w - 32.0, "{w}: {t:?}");
        }
        assert!(button(&h, CATALOG[20].name).is_none(), "{w}: the rest are on New");
        for i in 1..=3 {
            let recent = button(&h, &format!("Bao cao {i}.docx")).unwrap();
            assert!(recent.top() > tiles[0].bottom() && recent.bottom() < height, "{w}: {recent:?} in sight");
        }
    }
}

#[test]
fn new_has_every_template_under_its_group_and_finds_them_without_marks() {
    let mut h = harness("vi", "new", 1366.0, 2400.0);
    for t in CATALOG {
        let (tile, group) = (button(&h, t.name).unwrap(), h.get_by_role_and_label(Role::Label, t.group).rect());
        assert!(tile.top() > group.top(), "{} under {}", t.name, t.group);
    }
    let id = h.state().window_id("backstage_template_search");
    h.ctx.data_mut(|d| d.insert_temp(id, "quyet dinh".to_string()));
    h.run_steps(3);
    assert!(button(&h, "Quyết định").is_some() && button(&h, "Công văn").is_none());
}

/// The rows from top to bottom, all of one height, Options and About at the foot.
#[test]
fn the_side_menu_has_the_nexus_order() {
    let h = harness("en", "info", 1366.0, 726.0);
    let order = ["Back", "Home", "New", "Open", "Info", "Recover", "Save", "Save As", "Print", "Export", "Close", "Options", "About"];
    let rows: Vec<Rect> = order
        .iter()
        .map(|l| h.query_all_by_label(l).map(|n| n.rect()).find(|r| r.right() <= 210.0 && r.height() > 30.0).unwrap_or_else(|| panic!("no {l}")))
        .collect();
    for (pair, names) in rows.windows(2).zip(order.windows(2)) {
        assert!(pair[0].bottom() <= pair[1].top() + 0.5 && (pair[0].height() - pair[1].height()).abs() < 0.1, "{names:?} {pair:?}");
    }
    assert!(726.0 - rows[12].bottom() < 30.0, "About is at the foot: {:?}", rows[12]);
    assert!(rows[11].top() - rows[10].bottom() > 60.0, "Options is with it");
}

/// Tab reaches the tiles and Enter opens one.
#[test]
fn a_tile_opens_from_the_keyboard() {
    let mut h = harness("vi", "home", 1366.0, 726.0);
    let focused = |h: &App| h.query_all_by_role_and_label(Role::Button, "Công văn").any(|n| n.is_focused());
    for _ in 0..40 {
        h.key_press(egui::Key::Tab);
        h.run_steps(1);
        if focused(&h) {
            break;
        }
    }
    assert!(focused(&h));
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(!h.state().ui.backstage);
    assert!(h.state().session.doc.plain_text(wordcraft_doc::StoryRef::Body).contains("Kính gửi"));
}
