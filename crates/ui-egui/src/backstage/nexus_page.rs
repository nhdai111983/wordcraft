//! NexusOffice: the File page of the WPS layout: the side menu, Home and New, drawn as in every
//! Nexus app (`nexus_file_page`). Upstream's own layout keeps upstream's page (`super`).

use egui::{Ui, vec2};
use serde_json::json;
use wordcraft_engine::nexus_templates_vi::CATALOG;

use super::{Look, PAGES, bottom_links, go_to_page, keytip_letter, matching_templates, open_list, works_without_document};
use crate::nexus_file_page as page;
use crate::theme::{Tokens, regular, semibold};
use crate::{WordApp, icons};

/// A tile's picture: the shape of a page.
const TILE: egui::Vec2 = vec2(150.0, 194.0);

fn look(app: &WordApp, t: &Tokens) -> page::Look {
    let l = Look::new(t, app.wps);
    page::Look {
        text: l.text,
        off: l.text_off,
        selected: l.active,
        selected_text: l.active_text,
        bar: t.accent,
        hover: l.hover,
        line: t.border_strong,
        link: t.accent,
        regular,
        bold: semibold,
        rtl: crate::rtl::on(),
    }
}

/// The side menu's rows, under its back row (`top` to leave room for the window's own buttons).
/// Options and About stand at its foot; a window too short for all of it scrolls. True for Back.
pub(super) fn side_menu(app: &mut WordApp, ui: &mut Ui) -> bool {
    let look = look(app, &Tokens::get(ui.ctx()));
    let has_document = app.has_document();
    ui.spacing_mut().item_spacing.y = 0.0;
    let back = page::back_row(ui, &look, tl!("Back")).clicked();
    ui.add_space(8.0);
    egui::ScrollArea::vertical().id_salt("backstage_nav_scroll").auto_shrink([false, false]).show(ui, |ui| {
        let (room, from) = (ui.available_height(), ui.cursor().top());
        let row = |app: &mut WordApp, ui: &mut Ui, id: &str| {
            let Some((_, label, icon)) = PAGES.iter().find(|(p, _, _)| *p == id) else { return };
            let enabled = has_document || works_without_document(id);
            let row = page::Row { label: tl!(label), selected: app.ui.backstage_page == id, enabled };
            let resp = page::nav_row(ui, &look, &row, |ui, r, ink| icons::paint(ui.painter(), r, icon, ink, ink));
            if enabled
                && app.ui.keytips == crate::keytips::Phase::Backstage
                && let Some(letter) = keytip_letter(id)
            {
                let at = egui::Rect::from_min_size(resp.rect.min + vec2(16.0, 0.0), vec2(20.0, 16.0));
                crate::keytips::badge(ui, at, letter);
            }
            if resp.clicked() {
                go_to_page(app, id);
            }
        };
        for id in ["home", "new", "open"] {
            row(app, ui, id);
        }
        page::nav_line(ui, &look);
        for id in ["info", "recover", "save", "saveAs", "print", "export", "close"] {
            row(app, ui, id);
        }
        let links = bottom_links(app).into_iter().filter(|(_, id)| *id != "discord" || crate::nexus::COMMUNITY_URL.is_some()).collect::<Vec<_>>();
        let foot = page::ROW_H * (links.len() + 1) as f32;
        ui.add_space((room - (ui.cursor().top() - from) - foot).max(8.0));
        row(app, ui, "options");
        for (label, id) in links {
            let about = page::Row { label: tl!(label), selected: false, enabled: true };
            if page::nav_row(ui, &look, &about, |ui, r, ink| icons::paint(ui.painter(), r, "info", ink, ink)).clicked() {
                if id == "discord" {
                    let _ = app.run("ui.discord", json!({}));
                } else {
                    app.dialog = crate::dialogs::Dialog::open("about", app);
                }
            }
        }
    });
    back
}

/// A template: its `file.new` name, what it is called and the group it stands in.
struct Ready {
    id: &'static str,
    name: &'static str,
    group: &'static str,
}

/// The templates whose name contains `query`, in the order they are offered: in Vietnamese the
/// office documents first, then upstream's. The blank document isn't one of them.
fn ready(query: &str) -> Vec<Ready> {
    let vietnamese = crate::i18n::current().code() == "vi";
    let q = query.trim().to_lowercase();
    let ours = CATALOG
        .iter()
        .filter(|t| vietnamese && (q.is_empty() || t.name.to_lowercase().contains(&q) || t.keywords.contains(&q)))
        .map(|t| Ready { id: t.id, name: t.name, group: t.group });
    let theirs = matching_templates(query).into_iter().filter(|(_, id)| *id != "blank").map(|(label, id)| Ready {
        id,
        name: crate::i18n::tc("template", label),
        group: if matches!(id, "letter" | "resume") { tl!("Personal documents") } else { tl!("Other samples") },
    });
    ours.chain(theirs).collect()
}

/// One tile; a click makes the document and leaves the File page.
fn tile(app: &mut WordApp, ui: &mut Ui, look: &page::Look, id: &'static str, name: &str) {
    let ppp = ui.ctx().pixels_per_point();
    let region = app.session.region();
    let key = format!("page:{id}:{ppp}:{}-{}", region.language, region.territory);
    let picture = page::picture(ui.ctx(), &key, || {
        Box::new(move || {
            let mut s = wordcraft_engine::Session::new(wordcraft_doc::Document::new());
            // The blank tile shows the region's paper (#838).
            s.system_region = region;
            s.run("file.new", &json!({"template": id})).ok()?;
            let layout = s.export_layout();
            let first = layout.pages.first()?;
            let img = wordcraft_render::render_page(&s.doc, first, TILE.x / first.w * ppp, &crate::canvas::screen_render_options());
            Some(egui::ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &img.to_straight()))
        })
    });
    if page::tile(ui, look, TILE, name, egui::Color32::WHITE, picture.as_ref()).clicked() {
        let _ = app.run("file.new", json!({"template": id}));
        app.ui.backstage = false;
        app.canvas.want_focus = true;
    }
}

/// Home: a blank document and as many templates as one row holds, then Recent.
pub(super) fn home(app: &mut WordApp, ui: &mut Ui) {
    let look = look(app, &Tokens::get(ui.ctx()));
    page::title(ui, &look, tl!("Home"));
    if page::section(ui, &look, tl!("New"), Some(tl!("See all templates ›"))) {
        app.ui.backstage_page = "new".into();
    }
    let fit = page::in_a_row(ui.available_width(), TILE.x);
    crate::rtl::horizontal_top(ui, |ui| {
        ui.spacing_mut().item_spacing.x = page::GAP;
        tile(app, ui, &look, "blank", crate::i18n::tc("template", "Blank document"));
        for t in ready("").into_iter().take(fit - 1) {
            tile(app, ui, &look, t.id, t.name);
        }
    });
    ui.add_space(20.0);
    open_list(app, ui);
}

/// New's built-in part: a blank document when nothing is searched for, then the templates found,
/// each under its group. False when `query` finds none.
pub(super) fn gallery(app: &mut WordApp, ui: &mut Ui, query: &str) -> bool {
    let look = look(app, &Tokens::get(ui.ctx()));
    if query.trim().is_empty() {
        tile(app, ui, &look, "blank", crate::i18n::tc("template", "Blank document"));
        ui.add_space(20.0);
    }
    let found = ready(query);
    for (i, first) in found.iter().enumerate() {
        if found.iter().take(i).any(|t| t.group == first.group) {
            continue;
        }
        page::section(ui, &look, first.group, None);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(page::GAP, 14.0);
            for t in found.iter().filter(|t| t.group == first.group) {
                tile(app, ui, &look, t.id, t.name);
            }
        });
        ui.add_space(20.0);
    }
    !found.is_empty()
}

#[cfg(test)]
mod tests;
