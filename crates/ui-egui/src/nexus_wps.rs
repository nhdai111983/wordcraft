//! NexusOffice layout in the style of WPS Office (its "Universal UI"; Henry's approved mockup,
//! 2026-10-24). Only the layout is borrowed: every icon is drawn in code (`icons.rs`) and the
//! colours are the app's own (`theme.rs`).
//!
//! There is no title bar: the NexusOffice window's tab strip (or the system's title bar in the
//! stand-alone app) names the document. The app draws two rows:
//!
//! - [`bar`] (36 pt): File (opens Backstage), the Quick Access Toolbar, the ribbon tabs left
//!   aligned (» for the ones that don't fit; [`crate::nexus_tab_row`] says what gives way first); on the right the save state (with AutoSave in its menu), Search, Comments, Share and
//!   a "⋯" menu with what the title bar held besides (account, Editing/Reviewing, Customize).
//! - [`strip`] (56 pt): the current tab's groups as one flat row with no group titles, two rows of
//!   small buttons high (a large button is a small icon over one label line). A group's
//!   dialog launcher moves to its right-click menu, and the groups the window has no room for
//!   fold into a "…" menu at the end of the row instead of being cut off.
//!
//! The groups themselves are upstream's ([`crate::ribbon::tab_groups`]); [`group_begin`] and
//! [`group_end`], called by [`crate::widgets::group_titled`], decide which of them each row draws.

use egui::{Align2, Color32, Id, Rect, Response, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;

use crate::nexus_home_strip as home_strip;
use crate::nexus_tab_row::{CLOSER, GAP, Plan, Row, SEARCH_BUTTON, Step, Tab};
use crate::theme::{Tokens, regular, semibold};
use crate::{WordApp, icons};

/// Height of the top row (File, Quick Access, tabs, Share).
pub const BAR_H: f32 = 36.0;
/// Height of the command strip under it: two rows of small buttons, or a large button's 20 px
/// icon over its label ([`crate::widgets::COMPACT_H`] plus 3 pt above and below).
pub const STRIP_H: f32 = crate::widgets::COMPACT_H + 6.0;
/// Height of the top row's buttons and search box.
const CONTROL_H: f32 = 28.0;
/// Width kept at the end of the strip for the "…" button.
const OVERFLOW_W: f32 = 30.0;
/// Width of the » button that holds the tabs the top row has no room for.
const MORE_TABS_W: f32 = 26.0;
/// The save state's short form when it is a tick alone, and Comments and Share as buttons.
const ICON_W: f32 = 32.0;
const SHARE_ICON_W: f32 = 38.0;

/// The File (Tệp) button.
pub fn file_button_id() -> Id {
    Id::unique("nexus_wps_file")
}
/// The strip's "…" button, shown when groups don't fit.
pub fn overflow_button_id() -> Id {
    Id::unique("nexus_wps_overflow")
}
/// The save state ("Saved" / "Not saved" / "Saving…"), which opens AutoSave and Save.
pub fn save_state_id() -> Id {
    Id::unique("nexus_wps_save_state")
}
/// The top row's "⋯" menu (account, Editing/Reviewing, Customize).
pub fn more_button_id() -> Id {
    Id::unique("nexus_wps_more")
}
/// The search box.
pub fn search_id() -> Id {
    Id::unique("nexus_wps_search")
}

/// The » button with the tabs that don't fit.
pub fn more_tabs_id() -> Id {
    Id::unique("nexus_wps_more_tabs")
}

/// What the top row knows from the frame before.
#[derive(Clone, Default, PartialEq)]
struct Known {
    /// The width of the Quick Access buttons, which is known only once they are drawn.
    quick: f32,
    plan: Option<Plan>,
}

fn row_id() -> Id {
    Id::unique("nexus_wps_row")
}

/// Where the last frame drew the items of the top row.
#[cfg(test)]
type Items = Vec<(String, Rect)>;
#[cfg(test)]
fn items_id() -> Id {
    Id::unique("nexus_wps_row_items")
}

/// Notes for the tests where an item of the top row is.
fn drawn(ui: &Ui, name: &str, r: Rect) {
    #[cfg(test)]
    ui.data_mut(|d| d.get_temp_mut_or_default::<Items>(items_id()).push((name.to_owned(), r)));
    #[cfg(not(test))]
    let _ = (ui, name, r);
}

fn text_width(ui: &Ui, text: &str, font: egui::FontId) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER).size().x
}

/// The save state in words, at its colour, and whether it is "Saved".
fn save_words(app: &WordApp, dark: bool, t: &Tokens) -> (&'static str, Color32, bool) {
    if app.services.async_saves.as_ref().is_some_and(|s| s.pending() > 0) {
        (tl!("Saving…"), t.text_dim, false)
    } else if !app.session.dirty && app.session.path.is_some() {
        (tl!("Saved"), saved_color(dark), true)
    } else {
        (tl!("Not saved"), t.text_dim, false)
    }
}

/// The save state's width, whole or short: "Saved" is its tick alone then, the others lose their
/// arrow.
fn save_width(ui: &Ui, text: &str, saved: bool, short: bool) -> f32 {
    let tw = text_width(ui, text, regular(12.0));
    match (short, saved) {
        (true, true) => ICON_W,
        (true, false) => tw + 12.0,
        (false, _) => 8.0 + if saved { 20.0 } else { 0.0 } + tw + 4.0 + crate::widgets::DROPDOWN + 8.0,
    }
}

/// The widths of the top row's items. The save state counts at its widest, so that saving doesn't
/// move the tabs.
fn row_widths(ui: &Ui, app: &WordApp, tabs: &[(String, bool)], quick: f32) -> Row {
    let states = [(tl!("Saving…"), false), (tl!("Saved"), true), (tl!("Not saved"), false)];
    let save = |short: bool| states.iter().map(|(text, saved)| save_width(ui, text, *saved, short)).fold(0.0, f32::max);
    let word = |text: &str, font: egui::FontId, around: f32| text_width(ui, text, font) + around;
    Row {
        tabs: row_tabs(tabs)
            .map(|(tab, custom)| Tab {
                width: word(tab_label(tab, *custom), semibold(13.0), 20.0),
                contextual: is_contextual(tab, *custom),
                active: *tab == app.ui.tab,
            })
            .collect(),
        fixed: CONTROL_H + GAP + 6.0 + 12.0,
        quick,
        save: if app.has_document() { [save(false), save(true)] } else { [0.0; 2] },
        comments: [word(tl!("Comments"), regular(12.0), 38.0), ICON_W],
        share: [word(tl!("Share"), semibold(12.0), 44.0), SHARE_ICON_W],
        play: 0.0,
    }
}

/// The tabs the row shows: File's own button stands for File.
fn row_tabs(tabs: &[(String, bool)]) -> impl Iterator<Item = &(String, bool)> {
    tabs.iter().filter(|(n, custom)| *custom || n != "File")
}

/// A custom tab's name is the user's own text: shown as typed.
fn tab_label(tab: &str, custom: bool) -> &str {
    if custom { tab } else { tl!(tab) }
}

fn is_contextual(tab: &str, custom: bool) -> bool {
    !custom && wordcraft_engine::ribbon::CONTEXTUAL_TABS.contains(&tab)
}

/// Draw the layout's top panels: the top row always, the command strip when `ribbon` (not in
/// Focus). Reading mode keeps the top row and shows the reading controls under it.
pub fn show(app: &mut WordApp, ui: &mut Ui, ribbon: bool) {
    let t = Tokens::get(ui.ctx());
    let tabs = (!app.session.view.read_mode).then(|| crate::ribbon::sync_tabs(app));
    bar(app, ui, &t, tabs.as_ref().map_or(&[][..], |(tabs, _)| tabs.as_slice()));
    if !ribbon {
        return;
    }
    match tabs {
        None => crate::ribbon::reading_toolbar(app, ui, t),
        Some((_, user_tabs)) if !app.ui.ribbon_collapsed => strip(app, ui, &t, &user_tabs),
        Some(_) => {}
    }
}

/// The File button's fill: the accent, faint, over the row (a little stronger under the pointer).
pub(crate) fn file_fill(t: &Tokens, hovered: bool) -> Color32 {
    t.ribbon.lerp_to_gamma(t.accent, if hovered { 0.16 } else { 0.08 })
}

/// File's label on `fill`: the accent's ink, darkened toward the body text as far as 4.5:1 needs
/// (a light accent's own ink is close to the limit on white already).
pub(crate) fn file_ink(t: &Tokens, fill: Color32) -> Color32 {
    [0.0, 0.2, 0.4, 0.6, 0.8]
        .iter()
        .map(|k| t.accent_text.lerp_to_gamma(t.text, *k))
        .find(|ink| crate::theme::contrast_ratio(*ink, fill) >= 4.5)
        .unwrap_or(t.text)
}

/// The colour "Saved" is written in: green that keeps 4.5:1 on the row in either theme.
fn saved_color(dark: bool) -> Color32 {
    if dark { Color32::from_rgb(0x6E, 0xE7, 0xB7) } else { Color32::from_rgb(0x04, 0x78, 0x57) }
}

/// The top row.
fn bar(app: &mut WordApp, ui: &mut Ui, t: &Tokens, tabs: &[(String, bool)]) {
    // Stand-alone on macOS the window has no title bar: the row sits beside the traffic lights and
    // moves the window. Embedded, the NexusOffice window's own tab strip does that.
    let mac = app.integrated_titlebar && !app.embedded;
    let height = if mac { BAR_H.max(app.mac_titlebar.height) } else { BAR_H };
    let left = if mac { app.mac_titlebar.content_left.clamp(0.0, f32::from(i8::MAX)) as i8 } else { 12 };
    egui::Panel::top("wps_bar")
        .exact_size(height)
        .show_separator_line(false)
        .frame(egui::Frame::NONE.fill(t.ribbon).inner_margin(egui::Margin { left, right: 10, top: 0, bottom: 0 }))
        .show(ui, |ui| {
            let full = ui.max_rect();
            if mac {
                let drag = ui.interact(full, ui.scope_id().with("wps_drag"), Sense::click_and_drag());
                if drag.drag_started() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    let max = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
                }
            }
            let last: Known = ui.data(|d| d.get_temp(row_id())).unwrap_or_default();
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(items_id(), Items::new()));
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                let file = file_button(ui, app, t);
                drawn(ui, "File", file.rect);
                let room = ui.available_width();
                let mut row = row_widths(ui, app, tabs, last.quick);
                let mut plan = row.plan(room, MORE_TABS_W, last.plan.as_ref());
                if plan.at(Step::NoQuick) {
                    ui.add_space(8.0);
                } else {
                    let left = ui.cursor().min.x;
                    ui.add_space(8.0);
                    crate::chrome::quick_access(ui, app);
                    ui.add_space(6.0);
                    let (d, _) = ui.allocate_exact_size(vec2(1.0, 20.0), Sense::hover());
                    ui.painter().rect_filled(d, 0.0, t.border);
                    drawn(ui, "Quick Access", Rect::from_x_y_ranges(left + 8.0..=d.max.x, d.y_range()));
                    ui.add_space(8.0);
                    row.quick = room - ui.available_width();
                    plan = row.plan(room, MORE_TABS_W, last.plan.as_ref());
                }
                let now = Known { quick: row.quick, plan: Some(plan.clone()) };
                if now != last {
                    ui.data_mut(|d| d.insert_temp(row_id(), now));
                    ui.ctx().request_repaint();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                    more_menu(ui, app, t, &plan);
                    ui.scope(|ui| {
                        // No document open (#1129): nothing to share or comment on.
                        if !app.has_document() {
                            ui.disable();
                        }
                        share_button(ui, app, t, plan.at(Step::ShareIcon));
                        if !plan.at(Step::NoComments) {
                            comments_button(ui, app, t, plan.at(Step::CommentsIcon));
                        }
                    });
                    if !plan.at(Step::NoSearch) {
                        search_box(ui, app, t, plan.search);
                    }
                    if app.has_document() {
                        ui.add_space(6.0);
                        save_state(ui, app, t, plan.at(Step::SaveShort));
                    }
                    ui.add_space(12.0);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        tab_row(ui, app, t, tabs, full.height(), (&row, &plan));
                    });
                });
            });
            ui.painter().hline(full.x_range(), full.max.y - 0.5, Stroke::new(1.0, t.border.gamma_multiply(0.6)));
        });
}

/// File (Tệp): the three bars and the word on a faint accent, opening Backstage as File does.
fn file_button(ui: &mut Ui, app: &mut WordApp, t: &Tokens) -> Response {
    let label = tl!("File");
    let font = semibold(13.0);
    let tw = ui.painter().layout_no_wrap(label.to_string(), font.clone(), t.accent_text).size().x;
    let (r, _) = ui.allocate_exact_size(vec2(10.0 + 16.0 + 6.0 + tw + 12.0, CONTROL_H), Sense::hover());
    let resp = ui.interact(r, file_button_id(), Sense::click());
    let fill = file_fill(t, resp.hovered());
    let ink = file_ink(t, fill);
    ui.painter().rect_filled(r, 6.0, fill);
    icons::paint(ui.painter(), Rect::from_center_size(pos2(r.min.x + 18.0, r.center().y), vec2(16.0, 16.0)), "hamburger", ink, ink);
    ui.painter().text(pos2(r.min.x + 32.0, r.center().y), Align2::LEFT_CENTER, label, font, ink);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if app.ui.keytips == crate::keytips::Phase::Tabs {
        crate::keytips::record_tab(r, "File", &app.ui.keytip_prefix, &mut app.keytip_rects);
    }
    if resp.clicked() {
        let _ = app.run("ui.tab", json!({"tab": "File"}));
    }
    resp
}

/// The ribbon tabs, left aligned: the active one in the accent, semibold, underlined. Those the
/// plan has no room for are in a » menu.
fn tab_row(ui: &mut Ui, app: &mut WordApp, t: &Tokens, tabs: &[(String, bool)], height: f32, (row, plan): (&Row, &Plan)) {
    let tabs: Vec<&(String, bool)> = row_tabs(tabs).collect();
    let labels: Vec<&str> = tabs.iter().map(|(tab, custom)| tab_label(tab, *custom)).collect();
    let fits = &plan.tabs;
    let side = if plan.at(Step::TabsClose) { 10.0 - CLOSER / 2.0 } else { 10.0 };
    for ((((tab, custom), shown), item), fit) in tabs.iter().zip(&labels).zip(&row.tabs).zip(fits) {
        if !fit {
            continue;
        }
        let (r, resp) = ui.allocate_exact_size(vec2(plan.tab_width(item), height), Sense::click());
        if app.ui.keytips == crate::keytips::Phase::Tabs {
            crate::keytips::record_tab(r, tab, &app.ui.keytip_prefix, &mut app.keytip_rects);
        }
        drawn(ui, tab, r);
        let active = app.ui.tab == *tab && !app.ui.backstage;
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, *shown));
        if resp.hovered() && !active {
            ui.painter().rect_filled(r.shrink2(vec2(2.0, 6.0)), 6.0, t.hover);
        }
        let color = if active || is_contextual(tab, *custom) { t.accent_text } else { t.text };
        ui.painter().text(r.center(), Align2::CENTER_CENTER, *shown, if active { semibold(13.0) } else { regular(13.0) }, color);
        if active {
            ui.painter().rect_filled(Rect::from_min_max(pos2(r.min.x + side, r.max.y - 2.0), pos2(r.max.x - side, r.max.y)), 1.0, t.accent);
        }
        if resp.clicked() {
            let _ = app.run("ui.tab", json!({"tab": tab}));
        }
        if resp.double_clicked() {
            let _ = app.run("ui.collapseRibbon", json!({}));
        }
        resp.context_menu(|ui| crate::widgets::customize_menu_items(ui, app));
    }
    let left_out: Vec<(&str, &str)> =
        tabs.iter().zip(&labels).zip(fits).filter(|(_, fit)| !**fit).map(|(((tab, _), shown), _)| (tab.as_str(), *shown)).collect();
    if !left_out.is_empty() {
        let (r, _) = ui.allocate_exact_size(vec2(MORE_TABS_W, height), Sense::hover());
        let resp = ui.interact(r, more_tabs_id(), Sense::click());
        drawn(ui, "More tabs", r);
        if resp.hovered() {
            ui.painter().rect_filled(r.shrink2(vec2(0.0, 6.0)), 6.0, t.hover);
        }
        // The tabs of what is selected are in there: said by the colour, and by the button's name.
        let ink = if plan.hides_contextual(row) { t.accent_text } else { t.icon };
        icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(14.0, 14.0)), "chevronDoubleRight", ink, ink);
        let tip = format!("{}: {}", tl!("More tabs"), left_out.iter().map(|(_, shown)| *shown).collect::<Vec<_>>().join(", "));
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &tip));
        let resp = resp.on_hover_text(&tip);
        egui::Popup::menu(&resp).show(|ui| {
            for (tab, shown) in left_out {
                if ui.selectable_label(false, shown).clicked() {
                    let _ = app.run("ui.tab", json!({"tab": tab}));
                    ui.close();
                }
            }
        });
    }
}

/// The save state: "Saved" with a check, "Not saved", or "Saving…" while the browser's save
/// picker works. A click opens AutoSave, Save, Save As and Rename.
fn save_state(ui: &mut Ui, app: &mut WordApp, t: &Tokens, short: bool) {
    let (text, color, saved) = save_words(app, ui.visuals().dark_mode, t);
    let font = regular(12.0);
    let tw = text_width(ui, text, font.clone());
    let (r, _) = ui.allocate_exact_size(vec2(save_width(ui, text, saved, short), CONTROL_H), Sense::hover());
    drawn(ui, "Save state", r);
    let resp = ui.interact(r, save_state_id(), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 6.0, t.hover);
    }
    if saved {
        icons::paint(ui.painter(), Rect::from_center_size(pos2(r.min.x + 16.0, r.center().y), vec2(15.0, 15.0)), "check", color, color);
    }
    let x = r.min.x + if short { 6.0 } else { 8.0 } + if saved { 20.0 } else { 0.0 };
    if !(short && saved) {
        ui.painter().text(pos2(x, r.center().y), Align2::LEFT_CENTER, text, font, color);
    }
    if !short {
        let c = pos2(x + tw + 4.0 + crate::widgets::DROPDOWN / 2.0, r.center().y);
        let c = Rect::from_center_size(c, vec2(crate::widgets::DROPDOWN, crate::widgets::DROPDOWN));
        icons::paint(ui.painter(), c, "dropdown", t.text_dim, t.text_dim);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    let resp = if short { resp.on_hover_text(text) } else { resp };
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_min_width(220.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
            crate::chrome::autosave_switch(ui, app);
        });
        ui.separator();
        crate::ribbon::mi(ui, app, "Save", "file.save", json!({}));
        crate::ribbon::mi(ui, app, "Save As", "file.saveAs", json!({}));
        crate::ribbon::mi(ui, app, "Rename Document", "file.rename", json!({}));
    });
}

/// The search box ("Tell me"): a click (or its shortcut, `tools.search`) opens Search. At the width of
/// a button it is the magnifier alone.
fn search_box(ui: &mut Ui, app: &mut WordApp, t: &Tokens, width: f32) {
    let narrow = width <= SEARCH_BUTTON;
    let (r, _) = ui.allocate_exact_size(vec2(width, CONTROL_H), Sense::hover());
    drawn(ui, "Search", r);
    let resp = ui.interact(r, search_id(), Sense::click());
    ui.painter().rect(r, 8.0, if resp.hovered() { t.input } else { t.panel }, Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
    let icon_x = if narrow { r.center().x } else { r.min.x + 16.0 };
    icons::paint(ui.painter(), Rect::from_center_size(pos2(icon_x, r.center().y), vec2(14.0, 14.0)), "search", t.text_dim, t.accent);
    let ph = tl!("Search commands and help");
    if !narrow {
        // One word where the sentence would be cut.
        let shown = if text_width(ui, ph, regular(12.0)) <= width - 38.0 { ph } else { tl!("Search") };
        ui.painter().with_clip_rect(r.shrink2(vec2(8.0, 0.0))).text(
            pos2(r.min.x + 30.0, r.center().y),
            Align2::LEFT_CENTER,
            shown,
            regular(12.0),
            t.text_dim,
        );
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, ph));
    if app.ui.keytips == crate::keytips::Phase::Tabs {
        app.keytip_rects.push((r, crate::keytips::SEARCH_LETTER.to_string()));
    }
    let tip = match crate::widgets::shortcut_text(app, "tools.search") {
        k if k.is_empty() => tl!("Search").to_string(),
        k => format!("{} ({k})", tl!("Search")),
    };
    if resp.on_hover_text(tip).clicked() {
        let _ = app.run("tools.search", json!({}));
    }
}

/// Comments: opens the Comments pane; `narrow`, the icon only.
fn comments_button(ui: &mut Ui, app: &mut WordApp, t: &Tokens, narrow: bool) {
    let label = tl!("Comments");
    let font = regular(12.0);
    let tw = if narrow { 0.0 } else { ui.painter().layout_no_wrap(label.to_string(), font.clone(), t.text).size().x + 6.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(8.0 + 16.0 + tw + 8.0, CONTROL_H), Sense::click());
    drawn(ui, "Comments", r);
    let on = ui.is_enabled();
    if resp.hovered() && on {
        ui.painter().rect_filled(r, 6.0, t.hover);
    }
    let (ic, tc) = if on { (t.icon, t.text) } else { (t.text_disabled, t.text_disabled) };
    icons::paint(ui.painter(), Rect::from_center_size(pos2(r.min.x + 16.0, r.center().y), vec2(16.0, 16.0)), "comment", ic, t.accent);
    if !narrow {
        ui.painter().text(pos2(r.min.x + 30.0, r.center().y), Align2::LEFT_CENTER, label, font, tc);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, on, label));
    if resp.on_hover_text(label).clicked() {
        let _ = app.run("view.commentsPane", json!({}));
    }
}

/// Share: the accent fill and its text colour; exports a copy to share, as upstream's does.
fn share_button(ui: &mut Ui, app: &mut WordApp, t: &Tokens, short: bool) {
    let label = tl!("Share");
    let font = semibold(12.0);
    let w = if short { SHARE_ICON_W } else { 12.0 + 14.0 + 6.0 + text_width(ui, label, font.clone()) + 12.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(w, CONTROL_H), Sense::click());
    drawn(ui, "Share", r);
    let on = ui.is_enabled();
    let fill = if !on {
        t.accent.gamma_multiply(0.45)
    } else if resp.hovered() {
        t.accent_text
    } else {
        t.accent
    };
    ui.painter().rect_filled(r, 8.0, fill);
    icons::paint(ui.painter(), Rect::from_center_size(pos2(r.min.x + 19.0, r.center().y), vec2(14.0, 14.0)), "share", t.on_accent, t.on_accent);
    if !short {
        ui.painter().text(pos2(r.min.x + 32.0, r.center().y), Align2::LEFT_CENTER, label, font, t.on_accent);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, on, label));
    if resp.on_hover_text(tl!("Export a copy to share (PDF, Word document)")).clicked() {
        let _ = app.run("ui.backstage", json!({"value": true, "page": "export"}));
    }
}

/// "⋯": what the title bar and the tab strip held besides — the account (your name, set in
/// Options), Editing or Reviewing, and Customize.
fn more_menu(ui: &mut Ui, app: &mut WordApp, t: &Tokens, plan: &Plan) {
    let (r, _) = ui.allocate_exact_size(vec2(CONTROL_H, CONTROL_H), Sense::hover());
    drawn(ui, "More options", r);
    let resp = ui.interact(r, more_button_id(), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 6.0, t.hover);
    }
    icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(18.0, 18.0)), "more", t.icon, t.accent);
    let tip = tl!("More options");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
    let resp = resp.on_hover_text(tip);
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_min_width(240.0);
        // What the row has no room for.
        for (step, label, id) in [
            (Step::NoQuick, "Save", "file.save"),
            (Step::NoQuick, "Undo", "edit.undo"),
            (Step::NoQuick, "Redo", "edit.redo"),
            (Step::NoSearch, "Search", "tools.search"),
            (Step::NoComments, "Comments", "view.commentsPane"),
        ] {
            if plan.at(step) {
                crate::ribbon::mi(ui, app, label, id, json!({}));
            }
        }
        if plan.at(Step::NoComments) {
            ui.separator();
        }
        // The account: initials as the title bar drew them, then the name.
        let initials: String = app.session.user_initials().chars().take(2).collect();
        let name = format!("{initials}  {}", app.session.author);
        if ui.button(name).on_hover_text(tl!("Account")).clicked() {
            let _ = app.run("ui.backstage", json!({"value": true, "page": "options", "pane": "general"}));
            ui.close();
        }
        ui.separator();
        ui.add_enabled_ui(app.has_document(), |ui| {
            let track = app.session.doc.settings.track_changes;
            if ui.selectable_label(!track, tl!("Editing — edit the document directly")).clicked() {
                let _ = app.run("review.trackChanges", json!({"value": false}));
                ui.close();
            }
            if ui.selectable_label(track, tl!("Reviewing — edits become suggestions")).clicked() {
                let _ = app.run("review.trackChanges", json!({"value": true}));
                ui.close();
            }
        });
        ui.separator();
        crate::widgets::customize_menu_items(ui, app);
        if app.ui.show_discord && crate::nexus::COMMUNITY_URL.is_some() && ui.button(tl!("Discord")).clicked() {
            let _ = app.run("ui.discord", json!({}));
            ui.close();
        }
    });
}

/// The command strip: the current tab's groups, those without room folded into one button each,
/// then "…" with the ones that have no room even for that ([`place_groups`]).
fn strip(app: &mut WordApp, ui: &mut Ui, t: &Tokens, user_tabs: &[wordcraft_engine::ribbon::TabEntry]) {
    egui::Panel::top("ribbon")
        .exact_size(STRIP_H)
        .frame(
            // One hairline under the band, the panel's own; no frame around the strip.
            egui::Frame::NONE.fill(t.ribbon).inner_margin(egui::Margin { left: 12, right: 8, top: 2, bottom: 3 }),
        )
        .show(ui, |ui| {
            // No document open (#1129): every command is greyed out but Help's.
            if !app.has_document() && app.ui.tab != "Help" {
                ui.disable();
            }
            // Right-click on the strip (outside a button): Customize Ribbon. Registered first, so
            // the buttons drawn over it keep their own clicks.
            let bg = ui.interact(ui.max_rect(), ui.scope_id().with("ribbon_background"), Sense::click());
            bg.context_menu(|ui| crate::widgets::customize_menu_items(ui, app));
            let key = Id::unique("nexus_wps_group_sizes").with((app.ui.tab.as_str(), crate::i18n::current().code()));
            let known: Vec<GroupSize> = ui.data(|d| d.get_temp(key)).unwrap_or_default();
            let full = ui.available_rect_before_wrap();
            let home = home_key(app);
            let plan = home.and_then(|key| home_plan(ui, key, &known, full.width()));
            let places = match &plan {
                Some(plan) => plan.places.clone(),
                None => place_groups(&known, full.width(), OVERFLOW_W),
            };
            let in_menu = places.iter().position(|p| *p == Place::Menu);
            let room = if in_menu.is_some() { (full.width() - OVERFLOW_W).max(0.0) } else { full.width() };
            #[cfg(test)]
            {
                let mut shown = known.clone();
                for (n, w) in plan.iter().flat_map(|p| &p.widths) {
                    if let Some(size) = shown.get_mut(*n) {
                        size.whole = *w;
                    }
                }
                ui.data_mut(|d| d.insert_temp(tests::plan_id(), (shown, places.clone(), room)));
            }
            let content = Rect::from_min_size(full.min, vec2(room, full.height()));
            // Salted with the tab: every tab's controls keep their own state (a stack's rows).
            let builder = egui::UiBuilder::new().id_salt(("wps_strip", app.ui.tab.as_str())).max_rect(content);
            let mut row = ui.new_child(builder.layout(egui::Layout::left_to_right(egui::Align::Min)));
            row.set_clip_rect(content.intersect(ui.clip_rect()));
            row.spacing_mut().item_spacing = vec2(2.0, 2.0);
            let gate = with_gate(ui.ctx(), Mode::Strip(places), || {
                home_strip::with_plan(&ui.ctx().clone(), plan.as_ref().map(|p| p.drawn), || crate::ribbon::tab_groups(app, &mut row, user_tabs));
            });
            let mut sizes = known;
            sizes.resize(gate.next, GroupSize::default());
            for (size, button) in sizes.iter_mut().zip(&gate.buttons) {
                size.button = *button;
            }
            // What a planned strip drew smaller than whole is kept apart.
            let small = home.map(|key| note_home(ui, key, &gate, plan.as_ref())).unwrap_or_default();
            for (n, (size, w)) in sizes.iter_mut().zip(&gate.widths).enumerate() {
                if let Some(w) = w.filter(|_| !small.contains(&n)) {
                    size.whole = w;
                }
            }
            if ui.data(|d| d.get_temp::<Vec<GroupSize>>(key)).as_ref() != Some(&sizes) {
                ui.data_mut(|d| d.insert_temp(key, sizes));
                ui.ctx().request_repaint();
            }
            let Some(from) = in_menu.filter(|from| *from < gate.next) else { return };
            let r = Rect::from_min_size(pos2(full.max.x - OVERFLOW_W + 4.0, full.min.y), vec2(OVERFLOW_W - 4.0, crate::widgets::COMPACT_H));
            let resp = ui.interact(r, overflow_button_id(), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, 6.0, t.hover);
            }
            icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(20.0, 20.0)), "more", t.icon, t.accent);
            let tip = tl!("More commands");
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
            let resp = resp.on_hover_text(tip);
            overflow_panel(app, ui, &resp, from, user_tabs);
        });
}

/// What the strip knows of the Home tab's groups beside their whole widths: their titles, and how
/// wide Paragraph Tools and Editing are when small.
#[derive(Clone, Default, PartialEq)]
struct HomeStrip {
    titles: Vec<String>,
    small: [f32; 2],
}

/// How the Home strip is drawn this frame.
struct HomePlan {
    places: Vec<Place>,
    drawn: (home_strip::Step, f32),
    /// The groups drawn at a width of their own, and that width.
    #[cfg(test)]
    widths: Vec<(usize, f32)>,
}

/// Where [`HomeStrip`] is kept, on the Home tab.
fn home_key(app: &WordApp) -> Option<Id> {
    (app.ui.tab == "Home").then(|| Id::unique("nexus_wps_home_strip").with(crate::i18n::current().code()))
}

/// The plan for a Home strip `width` wide, once its groups have been measured; `None` when they
/// have to fold instead, or the person's own ribbon lacks one of them or has groups after Voice.
fn home_plan(ui: &Ui, key: Id, known: &[GroupSize], width: f32) -> Option<HomePlan> {
    let home: HomeStrip = ui.data(|d| d.get_temp(key))?;
    let at = |title: &str| home.titles.iter().position(|t| t == tl!(title));
    let (tools, styles, editing, voice) = (at("Paragraph Tools")?, at("Styles")?, at("Editing")?, at("Voice")?);
    let ours = home.titles.iter().skip(voice).all(|t| t == tl!("Voice") || t == tl!("Editor"));
    if !ours || home.titles.len() != known.len() || known.iter().any(|g| g.whole <= 0.0 || !g.whole.is_finite()) {
        return None;
    }
    let whole = |n: usize| known.get(n).map_or(0.0, |g| g.whole);
    let gallery = home_strip::gallery_sizes(ui.ctx());
    let changing = [tools, styles, editing];
    let widths = home_strip::Widths {
        fixed: (0..voice).filter(|n| !changing.contains(n)).map(whole).sum(),
        tools: [whole(tools), home.small[0]],
        editing: [whole(editing), home.small[1]],
        tail: (voice..known.len()).map(whole).sum(),
        gallery,
        around: whole(styles) - gallery[1],
    };
    let drawn = home_strip::plan(&widths, width, OVERFLOW_W)?;
    let in_menu = drawn.0 >= home_strip::Step::VoiceInMenu;
    let places = (0..known.len()).map(|n| if in_menu && n >= voice { Place::Menu } else { Place::Whole }).collect();
    Some(HomePlan {
        places,
        drawn,
        #[cfg(test)]
        widths: vec![
            (tools, widths.tools[usize::from(drawn.0 >= home_strip::Step::SmallTools)]),
            (editing, widths.editing[usize::from(drawn.0 >= home_strip::Step::SmallEditing)]),
            (styles, widths.around + drawn.1),
        ],
    })
}

/// Remembers the Home groups a pass met; returns those it drew smaller than whole.
fn note_home(ui: &Ui, key: Id, gate: &Gate, plan: Option<&HomePlan>) -> Vec<usize> {
    use home_strip::Step;
    let old: HomeStrip = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    let mut new = HomeStrip { titles: gate.titles.clone(), small: old.small };
    let at = |title: &str| gate.titles.iter().position(|t| t == tl!(title));
    let step = plan.map_or(Step::Whole, |p| p.drawn.0);
    let mut small = Vec::new();
    for (i, (title, from)) in [("Paragraph Tools", Step::SmallTools), ("Editing", Step::SmallEditing)].into_iter().enumerate() {
        if let Some(n) = at(title).filter(|_| step >= from) {
            small.push(n);
            if let (Some(slot), Some(Some(w))) = (new.small.get_mut(i), gate.widths.get(n)) {
                *slot = *w;
            }
        }
    }
    // The gallery's width follows the plan, not the other way round.
    small.extend(at("Styles").filter(|_| plan.is_some()));
    if new != old {
        ui.data_mut(|d| d.insert_temp(key, new));
        ui.ctx().request_repaint();
    }
    small
}

/// Where the "…" panel was drawn last frame, while it is open: (its tab, its rect).
fn overflow_open_id() -> Id {
    Id::unique("nexus_wps_overflow_open")
}

/// The "…" panel: the groups from `from` on, under the button. Not an egui popup — only one of
/// those can be open, and the groups' own menus (Select, Shading…) are popups that must open
/// over it. It closes on Escape, on another tab, or on a click outside it (unless that click
/// was in one of the groups' menus).
fn overflow_panel(app: &mut WordApp, ui: &mut Ui, button: &Response, from: usize, user_tabs: &[wordcraft_engine::ribbon::TabEntry]) {
    let ctx = ui.ctx().clone();
    let mut open: Option<(String, Rect)> = ctx.data(|d| d.get_temp(overflow_open_id()));
    if button.clicked() {
        open = match open {
            Some(_) => None,
            None => Some((app.ui.tab.clone(), Rect::NOTHING)),
        };
    } else if let Some((tab, rect)) = &open {
        let outside =
            ctx.input(|i| i.pointer.primary_pressed() && i.pointer.interact_pos().is_some_and(|p| !rect.contains(p) && !button.rect.contains(p)));
        let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if *tab != app.ui.tab || escape || (outside && !egui::Popup::is_any_open(&ctx)) {
            open = None;
        }
    }
    let Some((tab, _)) = open else {
        ctx.data_mut(|d| d.remove::<(String, Rect)>(overflow_open_id()));
        return;
    };
    let area = egui::Area::new(overflow_open_id().with("area"))
        .order(egui::Order::Foreground)
        .pivot(Align2::RIGHT_TOP)
        .fixed_pos(button.rect.right_bottom() + vec2(0.0, 6.0))
        .constrain(true)
        .show(&ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                // No document open (#1129): greyed out but for Help, as the strip is.
                if !app.has_document() && app.ui.tab != "Help" {
                    ui.disable();
                }
                let builder = egui::UiBuilder::new().id_salt(("wps_overflow", tab.as_str())).layout(egui::Layout::left_to_right(egui::Align::Min));
                ui.scope_builder(builder, |ui| {
                    ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
                    with_gate(&ctx, Mode::Menu { from }, || crate::ribbon::tab_groups(app, ui, user_tabs));
                });
            });
        });
    let rect = area.response.rect;
    ctx.data_mut(|d| d.insert_temp(overflow_open_id(), (tab, rect)));
}

/// How many groups, from the first, fit in `room` points given their widths last drawn: all of
/// them (`usize::MAX`) when they fit. A group not measured yet counts as fitting, so it is drawn
/// (clipped at worst) and measured once.
pub fn fit_groups(widths: &[f32], room: f32) -> usize {
    let mut x = 0.0;
    for (i, w) in widths.iter().enumerate() {
        x += if w.is_finite() { w.max(0.0) } else { 0.0 };
        if x > room + 0.5 {
            return i;
        }
    }
    usize::MAX
}

/// A group's widths on the strip, its divider included.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct GroupSize {
    /// Drawn whole; 0 until it was measured.
    whole: f32,
    /// Folded into one button.
    button: f32,
}

/// How the strip shows a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Whole,
    /// One button with the group's name, whose panel holds the group.
    Button,
    /// In the "…" menu.
    Menu,
}

/// Where each group goes in `width` points, in their order: whole while it fits, else as one
/// button; the first group that doesn't fit even as a button and all after it go to the "…" menu,
/// for which `more` points are kept (only then).
fn place_groups(groups: &[GroupSize], width: f32, more: f32) -> Vec<Place> {
    let place = |room: f32| {
        let mut x = 0.0;
        let mut full = false;
        groups
            .iter()
            .map(|g| {
                let [whole, button] = [g.whole, g.button].map(|w| if w.is_finite() { w.max(0.0) } else { 0.0 });
                let (w, place) = if x + whole <= room + 0.5 { (whole, Place::Whole) } else { (button, Place::Button) };
                full |= x + w > room + 0.5;
                if full {
                    return Place::Menu;
                }
                x += w;
                place
            })
            .collect::<Vec<_>>()
    };
    let all = place(width);
    if all.contains(&Place::Menu) { place((width - more).max(0.0)) } else { all }
}

/// Which groups a pass over the tab draws.
#[derive(Clone, Debug, PartialEq)]
enum Mode {
    /// The strip: each group as planned (one the plan doesn't know yet is drawn whole, and so
    /// measured).
    Strip(Vec<Place>),
    /// The "…" menu: the groups from `from` on.
    Menu { from: usize },
}

/// A pass over the tab's groups: the mode, how many groups were met, the width of each the strip
/// drew whole, and the width each takes as a button.
#[derive(Clone, Debug)]
struct Gate {
    mode: Mode,
    next: usize,
    widths: Vec<Option<f32>>,
    buttons: Vec<f32>,
    /// The groups' titles, as shown.
    titles: Vec<String>,
    /// A stack in the group being drawn is still finding its layout, so the group's width this
    /// frame isn't its width: it is recorded as unknown (and the group drawn again).
    unsettled: bool,
}

impl Gate {
    fn new(mode: Mode) -> Self {
        Self { mode, next: 0, widths: Vec::new(), buttons: Vec::new(), titles: Vec::new(), unsettled: false }
    }
}

fn gate_id() -> Id {
    Id::unique("nexus_wps_gate")
}

/// Run `draw` with groups gated by `mode`; returns what the pass met.
fn with_gate(ctx: &egui::Context, mode: Mode, draw: impl FnOnce()) -> Gate {
    ctx.data_mut(|d| {
        d.insert_temp(gate_id(), Gate::new(mode.clone()));
        d.insert_temp(compact_id(), true);
    });
    draw();
    let gate = ctx.data_mut(|d| {
        d.remove::<bool>(compact_id());
        let gate = d.get_temp::<Gate>(gate_id());
        d.remove::<Gate>(gate_id());
        gate
    });
    gate.unwrap_or_else(|| Gate::new(mode))
}

fn compact_id() -> Id {
    Id::unique("nexus_wps_compact")
}

/// Whether the ribbon being drawn is the WPS strip (shorter: see [`crate::widgets::COMPACT_H`]).
pub(crate) fn compact(ui: &Ui) -> bool {
    ui.data(|d| d.get_temp::<bool>(compact_id())).unwrap_or(false)
}

/// A stack of controls (upstream draws them one under another) in the WPS strip. Two rows fit
/// as they are (the Font group's two rows). Three or more flow left to right in two rows (Cut and
/// Copy, then Format Painter), as narrow as two rows allow. What fits is found over a few frames
/// — one column, then one row, then from half that width up until the controls take two rows —
/// and kept per interface language.
pub(crate) fn compact_stack(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let key = ui.scope_id().with(("wps_stack", ui.next_auto_id(), crate::i18n::current().code()));
    let state: Option<StackFit> = ui.data(|d| d.get_temp(key));
    let spacing = |ui: &mut Ui| ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
    // Two rows run a point or two past the strip's content height at most; three can't fit.
    let two_rows = crate::widgets::COMPACT_H + 8.0;
    let (layout, max) = match state {
        None | Some(StackFit::Column | StackFit::Alone) => (egui::Layout::top_down(egui::Align::Min), None),
        Some(StackFit::MeasureRow) => (egui::Layout::left_to_right(egui::Align::Min), None),
        Some(StackFit::Rows { width, .. }) => (
            egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true),
            Some(Rect::from_min_size(ui.cursor().min, vec2(width.max(1.0), crate::widgets::COMPACT_H))),
        ),
    };
    let mut builder = egui::UiBuilder::new().layout(layout);
    if let Some(max) = max {
        builder = builder.max_rect(max);
    }
    let row = crate::widgets::small_h(ui);
    let r = ui.scope_builder(builder, |ui| {
        if state == Some(StackFit::Alone) {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space((crate::widgets::COMPACT_H - row) / 2.0);
        }
        spacing(ui);
        add(ui);
    });
    let size = r.response.rect.size();
    if !size.x.is_finite() || !size.y.is_finite() {
        return;
    }
    let next = match state {
        None if size.y <= row + 1.0 => Some(StackFit::Alone),
        None if size.y <= two_rows => Some(StackFit::Column),
        None => Some(StackFit::MeasureRow),
        Some(StackFit::MeasureRow) => Some(StackFit::Rows { total: size.x, width: (size.x / 2.0).ceil() }),
        // (A point past one row's width, so rounding never wraps its last control.)
        Some(StackFit::Rows { total, width }) if size.y > two_rows && width < total + 1.0 => {
            Some(StackFit::Rows { total, width: (width + (total * 0.15).max(12.0)).min(total + 1.0) })
        }
        _ => None,
    };
    if let Some(next) = next {
        ui.data_mut(|d| {
            d.insert_temp(key, next);
            if let Some(mut gate) = d.get_temp::<Gate>(gate_id()) {
                gate.unsettled = true;
                d.insert_temp(gate_id(), gate);
            }
        });
        ui.ctx().request_repaint();
    }
}

/// How a [`compact_stack`] lays its controls out.
#[derive(Clone, Copy, Debug, PartialEq)]
enum StackFit {
    /// One under another (they fit in two rows).
    Column,
    /// One control: on the strip's centre line, not up against its top edge.
    Alone,
    /// Being measured in one row.
    MeasureRow,
    /// Flowing in rows `width` wide; `total` is their width in one row.
    Rows { total: f32, width: f32 },
}

/// Where a group is being drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Slot {
    /// Upstream's ribbon (or any other caller): drawn as upstream draws it.
    Free,
    /// The WPS strip, as its group number `n`.
    Strip(usize),
    /// The WPS strip, folded into one button, as its group number `n`.
    Button(usize),
    /// The WPS "…" menu, as its group number `n`.
    Menu(usize),
}

impl Slot {
    /// Drawn by the WPS layout (no dialog launcher column).
    pub(crate) fn is_wps(self) -> bool {
        !matches!(self, Slot::Free)
    }

    /// In the WPS layout, the group's number and whether it is folded into a button.
    pub(crate) fn folded(self) -> Option<(usize, bool)> {
        match self {
            Slot::Free => None,
            Slot::Strip(n) | Slot::Menu(n) => Some((n, false)),
            Slot::Button(n) => Some((n, true)),
        }
    }
}

/// Called as the ribbon group shown as `title` starts: where it is drawn, or `None` when this pass
/// leaves it out.
pub(crate) fn group_begin(ui: &Ui, title: &str) -> Option<Slot> {
    let Some(mut gate) = ui.data(|d| d.get_temp::<Gate>(gate_id())) else { return Some(Slot::Free) };
    let n = gate.next;
    gate.next = n.saturating_add(1);
    gate.unsettled = false;
    let slot = match &gate.mode {
        Mode::Strip(places) => match places.get(n) {
            None | Some(Place::Whole) => Some(Slot::Strip(n)),
            Some(Place::Button) => Some(Slot::Button(n)),
            Some(Place::Menu) => None,
        },
        Mode::Menu { from } => (n >= *from).then_some(Slot::Menu(n)),
    };
    gate.buttons.push(crate::widgets::collapsed_width(ui, title));
    gate.titles.push(title.to_owned());
    ui.data_mut(|d| d.insert_temp(gate_id(), gate));
    slot
}

/// Called as a ribbon group ends, with the width it took (its divider included).
pub(crate) fn group_end(ui: &Ui, slot: Slot, width: f32) {
    let Slot::Strip(n) = slot else { return };
    ui.ctx().data_mut(|d| {
        let Some(mut gate) = d.get_temp::<Gate>(gate_id()) else { return };
        if gate.widths.len() <= n {
            gate.widths.resize(n.saturating_add(1), None);
        }
        let unsettled = std::mem::take(&mut gate.unsettled);
        if let Some(w) = gate.widths.get_mut(n) {
            // 0 = not known: the strip draws it (clipped at worst) and measures it again.
            *w = Some(if unsettled { 0.0 } else { width });
        }
        d.insert_temp(gate_id(), gate);
    });
}

/// The line between two groups of the strip, drawn once the second one starts on the same row, so
/// the last group ends in blank space instead of a line with nothing after it.
fn pending_divider(ui: &Ui) -> egui::Id {
    egui::Id::unique("nexus_wps_divider").with(ui.layer_id())
}

/// Leaves a divider at `x` for the next group to draw ([`draw_divider`]).
pub(crate) fn leave_divider(ui: &Ui, x: f32, y: egui::Rangef) {
    let id = pending_divider(ui);
    // Read before `data_mut`, which holds the context's lock.
    let frame = ui.ctx().cumulative_frame_nr();
    ui.data_mut(|d| d.insert_temp(id, (frame, x, y.min, y.max)));
}

/// Draws the divider the group before left, as the next group starts at `at`.
pub(crate) fn draw_divider(ui: &Ui, at: egui::Pos2, color: Color32) {
    let id = pending_divider(ui);
    let Some((frame, x, top, bottom)) = ui.data_mut(|d| d.remove_temp::<(u64, f32, f32, f32)>(id)) else { return };
    let y = egui::Rangef::new(top, bottom);
    if frame == ui.ctx().cumulative_frame_nr() && (x - at.x).abs() < 24.0 && y.contains(at.y + 8.0) {
        ui.painter().vline(x, y, Stroke::new(1.0, color));
    }
}

/// A group's right-click area, as large as the group was last frame. Registered before the
/// group's controls so they keep their own clicks.
pub(crate) fn group_menu_area(ui: &mut Ui, id_title: &str) -> Response {
    let id = ui.scope_id().with(("wps_group", id_title));
    let r = ui.data(|d| d.get_temp::<Rect>(id)).unwrap_or(Rect::NOTHING);
    ui.interact(r, id, Sense::click())
}

/// The group's right-click menu: its dialog (the launcher upstream draws in the corner), then
/// Customize. Remembers where the group is for [`group_menu_area`].
pub(crate) fn group_menu(ui: &mut Ui, area: Response, rect: Rect, title: &str, cmd: &str, app: &mut WordApp) {
    ui.data_mut(|d| d.insert_temp(area.id, rect));
    area.context_menu(|ui| {
        if ui.button(crate::i18n::fmt(tl!("{group} settings"), &[("group", title)])).clicked() {
            let _ = app.run(cmd, json!({}));
            ui.close();
        }
        ui.separator();
        crate::widgets::customize_menu_items(ui, app);
    });
}

#[cfg(test)]
#[path = "nexus_wps_row_tests.rs"]
mod row_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;

    type H = egui_kittest::Harness<'static, WordApp>;

    /// The sample document in the WPS layout, embedded as a tab of the NexusOffice window.
    fn harness(size: (f32, f32), lang: &str, setup: impl FnOnce(&mut WordApp)) -> H {
        let mut a = WordApp::new(wordcraft_engine::Session::new(wordcraft_engine::sample::sample_document()), crate::Services::default());
        a.wps = true;
        a.embedded = true;
        a.ui.language = lang.into();
        setup(&mut a);
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(size.0, size.1)).build_ui_state(
            |ui, app: &mut WordApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            a,
        );
        // Stacks and the "…" fold settle over a few frames.
        h.run_steps(12);
        h
    }

    /// Every text the last frame drew above `below`, the bottom of the strip.
    fn strip_texts(h: &H, below: f32) -> Vec<String> {
        fn texts(shape: &egui::Shape, below: f32, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(t) if t.pos.y < below => out.push(t.galley.text().to_string()),
                egui::Shape::Vec(v) => v.iter().for_each(|s| texts(s, below, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for s in &h.output().shapes {
            texts(&s.shape, below, &mut out);
        }
        out
    }

    /// What a Vietnamese strip shows as the English one does: a format's name, the sample
    /// document's heading font, and the letters drawn on the spelling and strikethrough icons.
    const KEPT_NAMES: [&str; 4] = ["Markdown", "Aptos Display", "abc", "ABC"];

    /// In a Vietnamese interface (QC 2026-12-24) no label on the eleven tabs' strips is left in
    /// English ("Check for Updates…" on Help), and none ends in "…": in a menu the ellipsis says
    /// "opens a dialog", on a button it reads as a word cut short.
    #[test]
    fn the_vietnamese_strip_has_no_english_and_no_ellipsis() {
        if !crate::i18n::catalogs_embedded() {
            return;
        }
        let tabs = ["Home", "Insert", "Draw", "Design", "Layout", "References", "Mailings", "Review", "View", "Developer", "Help"];
        // A word to translate: three letters or more.
        let worded = |line: &str| line.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() >= 3);
        let mut strips = [("en", Vec::new()), ("vi", Vec::new())];
        for (lang, drawn) in &mut strips {
            let mut h = harness((1600.0, 900.0), lang, |_| {});
            for tab in tabs {
                h.state_mut().ui.tab = tab.into();
                h.run_steps(12);
                let lines: std::collections::BTreeSet<String> =
                    strip_texts(&h, BAR_H + STRIP_H).iter().flat_map(|t| t.lines()).map(|l| l.trim().to_string()).filter(|l| worded(l)).collect();
                drawn.push((tab, lines));
            }
        }
        // What is drawn loses the "…"; the name a screen reader hears, and the tooltip, keep it.
        let Some(vi) = crate::i18n::Lang::from_code("vi") else { panic!("the Vietnamese catalog is embedded") };
        let mut h = harness((1600.0, 900.0), "vi", |a| a.ui.tab = "Help".into());
        h.run_steps(4);
        let name = crate::i18n::tr(vi, "Check for\nUpdates…").replace('\n', " ");
        assert!(name.ends_with('…') && h.query_by_label(&name).is_some(), "the update button is named {name:?}");
        let [(_, english), (_, vietnamese)] = strips;
        let mut wrong = Vec::new();
        for ((tab, en), (_, vi)) in english.iter().zip(&vietnamese) {
            assert!(en.len() > 3 && vi.len() > 3, "{tab} draws its labels: {en:?} {vi:?}");
            // Left as the English strip has it, and not a name.
            wrong.extend(vi.intersection(en).filter(|l| !KEPT_NAMES.contains(&l.as_str())).map(|l| format!("{tab}: {l:?} is English")));
            wrong.extend(vi.iter().filter(|l| l.ends_with('…')).map(|l| format!("{tab}: {l:?} ends in an ellipsis")));
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// NexusOffices#223: a ribbon button for a mode (a Draw pen) is a toggle to a screen reader,
    /// with its state; the pressed look alone told only sighted users. Action buttons are not.
    #[test]
    fn ribbon_modes_are_toggles_with_their_state() {
        use egui_kittest::kittest::NodeT;
        let mut h = harness((1600.0, 900.0), "en", |a| a.ui.tab = "Draw".into());
        let pencil = |h: &H| h.query_all_by_label("Pencil").next().map(|n| n.accesskit_node().toggled());
        assert_eq!(pencil(&h), Some(Some(egui::accesskit::Toggled::False)));
        h.state_mut().run("draw.pencil", serde_json::json!({})).unwrap();
        h.run_steps(4);
        assert_eq!(pencil(&h), Some(Some(egui::accesskit::Toggled::True)));
        h.state_mut().ui.tab = "Insert".into();
        h.run_steps(8);
        assert_eq!(h.query_all_by_label("Pictures").next().map(|n| n.accesskit_node().toggled()), Some(None));
    }

    fn click_id(h: &mut H, id: Id) {
        let r = h.ctx.read_response(id).map(|r| r.rect);
        let r = r.unwrap_or_else(|| panic!("{id:?} is not drawn"));
        h.input_mut().events.push(egui::Event::PointerMoved(r.center()));
        h.run_steps(1);
        for pressed in [true, false] {
            h.input_mut().events.push(egui::Event::PointerButton {
                pos: r.center(),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(1);
        }
        h.run_steps(4);
    }

    /// Embedded with the WPS layout there is no title bar (upstream's names the document, "…
    /// — Not saved", in the middle); File (Tệp) opens Backstage.
    #[test]
    fn no_title_bar_and_file_opens_backstage() {
        // Upstream's layout shows the document name in its title bar: the check below sees it.
        let up = harness((1440.0, 900.0), "en", |a| a.wps = false);
        assert!(up.query_by_label_contains(" — ").is_some(), "the title bar's document name is found when it is there");

        let mut h = harness((1440.0, 900.0), "vi", |_| {});
        assert!(h.query_by_label_contains(" — ").is_none(), "no title bar");
        assert!(h.query_by_label("Tự động lưu").is_none(), "AutoSave moved into the save state's menu");
        h.get_by_label("Tệp").click();
        h.run_steps(4);
        assert!(h.state().ui.backstage, "File opens Backstage");
    }

    /// The Quick Access Toolbar keeps working in the top row: Undo and Redo, and Save writes the
    /// document.
    #[test]
    fn quick_access_save_undo_and_redo_work() {
        let path = std::env::temp_dir().join(format!("nexus-wps-qat-{}.docx", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut h = harness((1440.0, 900.0), "en", |a| {
            a.run("text.insert", serde_json::json!({"text": "Xin chào "})).ok();
        });
        assert!(h.state().session.can_undo());
        // Upstream's Undo has its own History arrow beside it (#701): the button by its name.
        h.get_by_label("Undo Typing").click();
        h.run_steps(4);
        assert!(!h.state().session.can_undo(), "Undo undid the typing");
        h.get_by_label("Redo").click();
        h.run_steps(4);
        assert!(h.state().session.can_undo(), "Redo redid it");
        h.state_mut().session.path = Some(path.clone());
        h.state_mut().session.dirty = true;
        h.run_steps(2);
        h.get_by_label("Save").click();
        h.run_steps(6);
        assert!(path.exists(), "Save wrote the file");
        assert!(!h.state().session.dirty);
        // The save state says so, and its menu holds AutoSave.
        assert!(h.query_by_label("Saved").is_some());
        click_id(&mut h, save_state_id());
        assert!(h.query_by_label("AutoSave").is_some(), "AutoSave is in the save state's menu");
        let _ = std::fs::remove_file(&path);
    }

    /// Every tab, the contextual table tabs included, draws its strip at both window sizes
    /// without panicking, and no group is taller than two rows of the strip.
    #[test]
    fn every_tab_fits_the_strip_at_both_sizes() {
        let tabs = ["Home", "Insert", "Draw", "Design", "Layout", "References", "Mailings", "Review", "View", "Developer", "Help"];
        for size in [(1440.0, 900.0), (1024.0, 700.0)] {
            let mut h = harness(size, "vi", |a| {
                a.run("select.text", serde_json::json!({"text": "Equipment"})).ok();
            });
            for tab in tabs.iter().chain(&["Table Design", "Table Layout"]) {
                h.state_mut().run("ui.tab", serde_json::json!({"tab": tab})).ok();
                // The first look at a tab settles its stacks' rows over a few frames.
                h.run_steps(30);
                crate::widgets::TALL_GROUPS.with(|g| g.borrow_mut().clear());
                h.run_steps(1);
                let tall: Vec<String> = crate::widgets::TALL_GROUPS.with(|g| g.take());
                let too_tall: Vec<&String> = tall
                    .iter()
                    .filter(|g| g.rsplit(": ").next().and_then(|v| v.parse::<f32>().ok()).is_some_and(|v| v > crate::widgets::COMPACT_H + 8.0))
                    .collect();
                assert!(too_tall.is_empty(), "{tab} at {size:?}: {too_tall:?}");
                assert_eq!(h.state().ui.tab, *tab);
            }
        }
    }

    /// At 1024 pt the Home tab's last groups fold into "…": its menu shows them and they run.
    #[test]
    fn narrow_windows_fold_groups_into_the_overflow_menu() {
        let wide = harness((1920.0, 900.0), "en", |_| {});
        assert!(wide.ctx.read_response(overflow_button_id()).is_none(), "everything fits a wide window");

        let mut h = harness((1024.0, 700.0), "en", |_| {});
        assert!(h.query_by_label("Select").is_none(), "Editing folded away");
        click_id(&mut h, overflow_button_id());
        h.get_by_label("Select").click();
        h.run_steps(4);
        h.get_by_label_contains("Select All").click();
        h.run_steps(4);
        assert!(h.state().session.selects_whole_story(), "the folded group's command ran");
    }

    /// Search keeps its shortcut and its box; Comments and Share stay in the top row.
    #[test]
    fn search_comments_and_share_are_reachable() {
        let mut h = harness((1440.0, 900.0), "en", |_| {});
        let key = if cfg!(target_os = "macos") { None } else { Some((egui::Modifiers::ALT, egui::Key::Q)) };
        if let Some((m, k)) = key {
            h.key_press_modifiers(m, k);
            h.run_steps(4);
            assert!(matches!(h.state().dialog, Some(crate::dialogs::Dialog::Commands { .. })), "Alt+Q opens Search");
            h.state_mut().dialog = None;
            h.run_steps(2);
        }
        click_id(&mut h, search_id());
        assert!(matches!(h.state().dialog, Some(crate::dialogs::Dialog::Commands { .. })), "the box opens Search");
        h.state_mut().dialog = None;
        h.run_steps(2);
        let before = h.state().session.view.comments_pane;
        h.get_by_label("Comments").click();
        h.run_steps(4);
        assert_ne!(h.state().session.view.comments_pane, before, "Comments toggles the pane");
        h.get_by_label("Share").click();
        h.run_steps(4);
        assert!(h.state().ui.backstage && h.state().ui.backstage_page == "export", "Share exports a copy");
    }

    /// The "⋯" menu keeps what the title bar held: the account (the user's name).
    #[test]
    fn the_more_menu_names_the_account() {
        let mut h = harness((1440.0, 900.0), "en", |a| a.session.author = "Nguyễn Hữu Đại".into());
        click_id(&mut h, more_button_id());
        assert!(h.query_by_label_contains("Nguyễn Hữu Đại").is_some());
    }

    /// The strip's rows, inside its border: it stands under the tab row, whose File button is on
    /// that row's middle line.
    fn strip_rows(h: &H) -> std::ops::RangeInclusive<f32> {
        let top = h.ctx.read_response(file_button_id()).expect("File is drawn").rect.center().y + BAR_H / 2.0;
        top + 1.0..=top + STRIP_H - 1.0
    }

    /// The bordered shapes (fields, buttons that are on, tiles) of the strip that its clip cuts at
    /// the top or the bottom.
    fn cut_borders(h: &H) -> Vec<String> {
        fn walk(s: &egui::Shape, clip: Rect, out: &mut Vec<String>) {
            match s {
                egui::Shape::Rect(r) if r.stroke.width > 0.0 && r.stroke.color.a() > 0 && r.rect.width() < 600.0 => {
                    if clip.intersects(r.rect) && (r.rect.min.y < clip.min.y - 0.01 || r.rect.max.y > clip.max.y + 0.01) {
                        out.push(format!("{:?} in {clip:?}", r.rect));
                    }
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        let rows = strip_rows(h);
        for s in &h.output().shapes {
            if rows.contains(&s.clip_rect.min.y) && rows.contains(&s.clip_rect.max.y) {
                walk(&s.shape, s.clip_rect, &mut out);
            }
        }
        out
    }

    const TABS: [&str; 11] = ["Home", "Insert", "Draw", "Design", "Layout", "References", "Mailings", "Review", "View", "Developer", "Help"];

    /// A large button that is on (Draw › Select) had no bottom edge, and the second row of
    /// Layout's fields lost its bottom where the interface font is taller (Windows): every
    /// bordered control is whole on every tab, in the interface font and in a taller one.
    #[test]
    fn no_border_on_the_strip_is_cut() {
        for taller in [0.0, 3.0] {
            let mut h = harness((1600.0, 900.0), "vi", |_| {});
            h.ctx.all_styles_mut(|s| {
                for font in s.text_styles.values_mut() {
                    font.size += taller;
                }
            });
            for tab in TABS {
                h.state_mut().ui.tab = tab.into();
                h.run_steps(30);
                assert_eq!(cut_borders(&h), Vec::<String>::new(), "{tab}, text {taller} pt taller");
            }
        }
    }

    /// Layout's indent and spacing fields: two rows, whole, one under the other, their icons on
    /// each row's middle line.
    #[test]
    fn layout_fields_stand_in_two_whole_rows() {
        for taller in [0.0, 3.0] {
            let mut h = harness((1600.0, 900.0), "vi", |a| a.ui.tab = "Layout".into());
            h.ctx.all_styles_mut(|s| {
                for font in s.text_styles.values_mut() {
                    font.size += taller;
                }
            });
            h.run_steps(10);
            let fields: Vec<Rect> = h
                .query_all_by_role(egui::accesskit::Role::SpinButton)
                .map(|n| n.rect())
                .filter(|r| r.center().y < strip_rows(&h).end().max(0.0))
                .collect();
            assert_eq!(fields.len(), 4, "{fields:?}");
            let (top, bottom) = (fields[0], fields[2]);
            assert!(strip_rows(&h).contains(&top.min.y) && strip_rows(&h).contains(&bottom.max.y), "{fields:?}");
            assert!(bottom.min.y >= top.max.y + 1.0 && top.min.x == bottom.min.x, "rows apart, columns shared: {fields:?}");
        }
    }

    /// View › Show: the check boxes stand in columns, 8 pt or more apart, every row on one line.
    #[test]
    fn view_check_boxes_stand_in_columns() {
        for lang in ["vi", "en"] {
            if lang == "vi" && !crate::i18n::catalogs_embedded() {
                continue;
            }
            let mut h = harness((1600.0, 900.0), lang, |a| a.ui.tab = "View".into());
            h.run_steps(30);
            let l = crate::i18n::Lang::from_code(lang).expect("embedded");
            let rect = |name: &str| h.get_by_role_and_label(egui::accesskit::Role::CheckBox, crate::i18n::tr(l, name)).rect();
            let (ruler, grid, nav, white) = (rect("Ruler"), rect("Gridlines"), rect("Navigation Pane"), rect("Hide White Space"));
            assert!(
                (ruler.min.x - nav.min.x).abs() < 0.6 && (grid.min.x - white.min.x).abs() < 0.6,
                "{lang}: columns {ruler:?} {nav:?} {grid:?} {white:?}"
            );
            assert!((ruler.center().y - grid.center().y).abs() < 0.6 && (nav.center().y - white.center().y).abs() < 0.6, "{lang}: rows");
            assert!(grid.min.x - ruler.max.x.max(nav.max.x) >= 8.0, "{lang}: {} pt between the columns", grid.min.x - ruler.max.x.max(nav.max.x));
            assert!(nav.min.y >= ruler.max.y && strip_rows(&h).contains(&white.max.y), "{lang}: two whole rows");
        }
    }

    /// Where the strip leaves its plan for the tests: sizes, places and the room they were for.
    pub(super) fn plan_id() -> Id {
        Id::unique("nexus_wps_plan")
    }

    /// At every window width from 1000 to 1900 pt each group is whole, one button, or in "…", in
    /// the tab's order; and "…" only holds groups whose next button really has no room.
    #[test]
    fn every_group_keeps_a_place_at_every_width() {
        let mut h = harness((1000.0, 700.0), "vi", |_| {});
        let mut buttons = 0;
        for tab in ["Home", "Insert", "Review", "View"] {
            h.state_mut().ui.tab = tab.into();
            h.set_size(egui::vec2(1900.0, 700.0));
            h.run_steps(30);
            for width in (1000..=1900).step_by(20) {
                h.set_size(egui::vec2(width as f32, 700.0));
                h.run_steps(3);
                let (sizes, places, room) =
                    h.ctx.data(|d| d.get_temp::<(Vec<GroupSize>, Vec<Place>, f32)>(plan_id())).expect("the strip was planned");
                let at = format!("{tab} at {width}: {sizes:?} {places:?} in {room}");
                assert!(sizes.len() > 3 && sizes.len() == places.len() && sizes.iter().all(|g| g.whole > 0.0 && g.button > 0.0), "{at}");
                let on_strip = places.iter().take_while(|p| **p != Place::Menu).count();
                assert!(places.iter().skip(on_strip).all(|p| *p == Place::Menu), "in order: {at}");
                let used: f32 = sizes
                    .iter()
                    .zip(&places)
                    .map(|(g, p)| match p {
                        Place::Whole => g.whole,
                        Place::Button => g.button,
                        Place::Menu => 0.0,
                    })
                    .sum();
                assert!(used <= room + 0.5, "nothing is cut: {at}");
                let more = h.ctx.read_response(overflow_button_id()).is_some();
                assert_eq!(more, on_strip < places.len(), "\"…\" is there exactly when it holds a group: {at}");
                if let Some(next) = sizes.get(on_strip) {
                    assert!(room - used < next.button.min(next.whole), "room left for the next button: {at}");
                }
                buttons += places.iter().filter(|p| **p == Place::Button).count();
            }
        }
        assert!(buttons > 0, "some width folds a group");
    }

    #[test]
    fn groups_fold_before_they_leave_the_strip() {
        let g = |whole, button| GroupSize { whole, button };
        use Place::{Button, Menu, Whole};
        assert_eq!(place_groups(&[g(40.0, 20.0), g(60.0, 20.0)], 100.0, 30.0), [Whole, Whole], "no room is kept for an empty menu");
        assert_eq!(place_groups(&[g(40.0, 20.0), g(90.0, 20.0), g(30.0, 20.0)], 100.0, 30.0), [Whole, Button, Whole]);
        assert_eq!(place_groups(&[g(40.0, 20.0), g(90.0, 50.0), g(30.0, 20.0)], 100.0, 30.0), [Whole, Menu, Menu], "the order stays");
        assert_eq!(place_groups(&[g(0.0, 20.0), g(f32::NAN, f32::INFINITY)], 10.0, 30.0), [Whole, Whole], "not measured yet: drawn");
        assert_eq!(place_groups(&[], 10.0, 30.0), []);
    }

    /// A group the strip has no room for is one button with its name, which opens the group's
    /// commands: by the pointer, by Enter, and Escape closes it.
    #[test]
    fn a_group_without_room_is_one_button_that_opens_its_commands() {
        if let Some(vi) = crate::i18n::Lang::from_code("vi").filter(|_| crate::i18n::catalogs_embedded()) {
            let h = harness((1180.0, 900.0), "vi", |_| {});
            let name = crate::i18n::tr(vi, "Editing");
            assert!(h.query_by_role_and_label(egui::accesskit::Role::Button, name).is_some(), "{name} is on the strip at 1180 pt");
        }
        let mut h = harness((1180.0, 900.0), "en", |_| {});
        assert!(h.query_by_label("Select").is_none(), "Editing does not fit at 1180 pt");
        let button = |h: &H| h.get_by_role_and_label(egui::accesskit::Role::Button, "Editing").rect();
        let r = button(&h);
        assert!(strip_rows(&h).contains(&r.min.y) && strip_rows(&h).contains(&r.max.y) && r.height() > 40.0, "a large button on the strip: {r:?}");
        h.get_by_role_and_label(egui::accesskit::Role::Button, "Editing").click();
        h.run_steps(4);
        h.get_by_label("Select").click();
        h.run_steps(4);
        h.get_by_label_contains("Select All").click();
        h.run_steps(4);
        assert!(h.state().session.selects_whole_story(), "the folded group's command ran");
        assert!(h.query_by_label("Select").is_some(), "the panel stays open while it is used");
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        assert!(h.query_by_label("Select").is_none(), "Escape closes the panel");
        h.get_by_role_and_label(egui::accesskit::Role::Button, "Editing").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(4);
        assert!(h.query_by_label("Select").is_some(), "Enter opens it");
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        assert!(h.query_by_label("Select").is_none(), "Escape closes it again");
    }

    /// The Styles gallery starts with Normal, follows the caret's style, and shows its names whole
    /// where the tile has room.
    #[test]
    fn the_styles_gallery_starts_with_normal_and_follows_the_caret() {
        let mut h = harness((1600.0, 900.0), "en", |a| {
            // As a document saved by Word: Normal without a priority of its own.
            for st in &mut std::sync::Arc::make_mut(&mut a.session.doc.styles).styles {
                if st.id == "Normal" {
                    st.priority = None;
                }
            }
        });
        let on_strip = |h: &H, name: &str| {
            h.query_all_by_role_and_label(egui::accesskit::Role::Button, name).any(|n| strip_rows(h).contains(&n.rect().center().y))
        };
        assert!(on_strip(&h, "Normal"), "Normal is on the first page");
        let last = h.state().session.doc.styles.gallery().last().map(|s| crate::i18n::style_name(s)).expect("a gallery");
        assert!(!on_strip(&h, &last), "{last} needs scrolling");
        h.state_mut().run("para.style", serde_json::json!({"style": last})).expect("the style exists");
        h.run_steps(4);
        assert!(on_strip(&h, &last), "the gallery scrolled to the caret's style");
        h.state_mut().run("para.style", serde_json::json!({"style": "Normal"})).expect("Normal exists");
        h.run_steps(4);
        assert!(on_strip(&h, "Normal"), "and back");
        // The arrows still page through it: the caret's style only matters when it changes.
        let first = h
            .get_all_by_role_and_label(egui::accesskit::Role::Button, "Normal")
            .map(|n| n.rect())
            .find(|r| strip_rows(&h).contains(&r.center().y))
            .expect("Normal");
        let gallery_end = h.get_by_role_and_label(egui::accesskit::Role::Button, "Styles Pane").rect();
        h.hover_at(pos2(gallery_end.center().x, first.center().y));
        h.run_steps(2);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: pos2(gallery_end.center().x, first.center().y),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            h.run_steps(2);
        }
        h.run_steps(4);
        assert!(!on_strip(&h, "Normal"), "the down arrow turned the page");
    }

    #[test]
    fn groups_fit_from_the_first_and_unknown_widths_are_drawn() {
        assert_eq!(fit_groups(&[], 100.0), usize::MAX);
        assert_eq!(fit_groups(&[40.0, 40.0], 100.0), usize::MAX);
        assert_eq!(fit_groups(&[40.0, 40.0, 40.0], 100.0), 2);
        assert_eq!(fit_groups(&[120.0, 10.0], 100.0), 0);
        assert_eq!(fit_groups(&[40.0, 0.0, 40.0], 100.0), usize::MAX, "0 = not measured yet");
        assert_eq!(fit_groups(&[f32::NAN, f32::INFINITY, 40.0], 100.0), usize::MAX, "junk widths count as 0");
    }

    /// File's label keeps 4.5:1 on its faint accent fill, in both themes and with a chosen accent.
    #[test]
    fn file_label_is_readable_on_its_fill() {
        let accents = [
            None,
            Some(Color32::from_rgb(0x04, 0x78, 0x57)),
            Some(Color32::from_rgb(0xE1, 0x1D, 0x48)),
            Some(Color32::from_rgb(0xFA, 0xCC, 0x15)),
            Some(Color32::from_rgb(0xB4, 0x53, 0x09)),
        ];
        for base in [Tokens::light(), Tokens::dark()] {
            for accent in accents {
                let t = accent.map_or(base, |c| crate::theme::with_accent(base, c));
                for hovered in [false, true] {
                    let fill = file_fill(&t, hovered);
                    assert_ne!(fill, t.ribbon, "File keeps its tint");
                    let ratio = crate::theme::contrast_ratio(file_ink(&t, fill), fill);
                    assert!(ratio >= 4.5, "{accent:?} hovered {hovered}: {ratio}");
                }
                assert!(crate::theme::contrast_ratio(t.on_accent, t.accent) >= 4.5, "Share's text on the accent");
            }
        }
        for dark in [false, true] {
            let row = if dark { Tokens::dark().ribbon } else { Tokens::light().ribbon };
            assert!(crate::theme::contrast_ratio(saved_color(dark), row) >= 4.5, "Saved, dark {dark}");
        }
    }
}
