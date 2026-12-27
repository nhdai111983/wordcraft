use super::arrange::{align_menu, group_menu, rotate_menu, wrap_menu};
use super::common::{mi, size_menu, stack};
use super::language::mi_check;
use super::{MeasureExt, Sense, Tokens, Ui, WordApp, big, group, icons, json, menu_button, small, vec2};

// Layout › Margins, Orientation, Size and Columns: the caret section's setting has a check
// mark, as Text Direction's does (#1206).
pub(super) fn margins_items(ui: &mut Ui, app: &mut WordApp) {
    let current = wordcraft_engine::cmd::page::margins_preset_at(&app.session);
    // The two uniform presets name their margin in the measurement unit (`2,54 cm`, #838).
    for (l, k, uniform) in [
        ("Normal  {size} all", "normal", Some(72.0)),
        ("Narrow  {size} all", "narrow", Some(36.0)),
        ("Moderate", "moderate", None),
        ("Wide", "wide", None),
        ("Mirrored", "mirrored", None),
        ("Office 2003 Default", "office2003", None),
    ] {
        let label = match uniform {
            Some(pt) => crate::i18n::fmt(tl!(l), &[("size", &crate::options::length(pt))]),
            // NexusOffice (QC-DOC-05): no Microsoft product name in the menu; the preset is named
            // by what it is (1" top and bottom, 1.25" left and right).
            None if k == "office2003" => crate::i18n::fmt(
                crate::i18n::nexus_text("Classic  {size} left and right", "Cổ điển  trái, phải {size}"),
                &[("size", &crate::options::length(90.0))],
            ),
            None => l.to_string(),
        };
        // Mirrored margins come from the document as well as from the preset (#1181).
        let on = current == Some(k) || (k == "mirrored" && app.session.doc.settings.mirror_margins);
        mi_check(ui, app, &label, on, "layout.margins", json!({"preset": k}));
    }
    mi(ui, app, "Custom Margins…", "ui.dialog", json!({"name": "pageSetup"}));
}

pub(super) fn orientation_items(ui: &mut Ui, app: &mut WordApp) {
    let land = wordcraft_engine::cmd::page::sect(&app.session).landscape;
    mi_check(ui, app, "Portrait page", !land, "layout.orientation", json!({"value": "portrait"}));
    mi_check(ui, app, "Landscape page", land, "layout.orientation", json!({"value": "landscape"}));
}

pub(super) fn columns_items(ui: &mut Ui, app: &mut WordApp) {
    let current = wordcraft_engine::cmd::page::columns_preset_at(&app.session);
    for (l, k, params) in [
        ("One", "one", json!({"count": 1})),
        ("Two", "two", json!({"count": 2})),
        ("Three", "three", json!({"count": 3})),
        ("Left", "left", json!({"preset": "left"})),
        ("Right", "right", json!({"preset": "right"})),
    ] {
        mi_check(ui, app, l, current == Some(k), "layout.columns", params);
    }
    ui.separator();
    mi(ui, app, "More Columns…", "ui.dialog", json!({"name": "columns"}));
}

/// The gap between the two rows of indent and spacing fields in the WPS strip.
const ROW_GAP: f32 = 2.0;

/// Renders the Layout ribbon tab (Page Setup, Paragraph, Arrange).
pub(super) fn layout(app: &mut WordApp, ui: &mut Ui) {
    group(ui, "Page Setup", Some("layout.pageSetup"), app, |ui, app| {
        // Text Direction works on what the caret is in: table cells, a text box, else the section.
        let dir = wordcraft_engine::cmd::page::text_direction_at(&app.session);
        menu_button(
            ui,
            app,
            crate::widgets::MenuButtonOptions::new("textDirection", Some("Text\nDirection"), "Text Direction", true, "layout.textDirection"),
            |ui, app| {
                use wordcraft_doc::props::TextDirection;
                for (label, d) in [
                    ("Horizontal", TextDirection::Horizontal),
                    ("Rotate all text 90°", TextDirection::Down),
                    ("Rotate all text 270°", TextDirection::Up),
                ] {
                    mi_check(ui, app, label, dir == d, "layout.textDirection", json!({"value": d.ooxml()}));
                }
            },
        );
        menu_button(ui, app, crate::widgets::MenuButtonOptions::new("margins", Some("Margins"), "Margins", true, "layout.margins"), margins_items);
        menu_button(
            ui,
            app,
            crate::widgets::MenuButtonOptions::new("orientation", Some("Orientation"), "Orientation", true, "layout.orientation"),
            orientation_items,
        );
        menu_button(ui, app, crate::widgets::MenuButtonOptions::new("size", Some("Size"), "Size", true, "layout.size"), size_menu);
        menu_button(ui, app, crate::widgets::MenuButtonOptions::new("columns", Some("Columns"), "Columns", true, "layout.columns"), columns_items);
        stack(ui, |ui| {
            menu_button(ui, app, crate::widgets::MenuButtonOptions::new("breaks", Some("Breaks"), "Breaks", false, "layout.break"), |ui, app| {
                ui.label(egui::RichText::new(tl!("Page Breaks")).strong());
                mi(ui, app, "Page", "layout.break", json!({"kind": "page"}));
                mi(ui, app, "Column", "layout.break", json!({"kind": "column"}));
                mi(ui, app, "Text Wrapping", "layout.break", json!({"kind": "textWrapping"}));
                ui.label(egui::RichText::new(tl!("Section Breaks")).strong());
                mi(ui, app, "Next Page", "layout.break", json!({"kind": "nextPage"}));
                mi(ui, app, "Continuous", "layout.break", json!({"kind": "continuous"}));
                mi(ui, app, "Even Page", "layout.break", json!({"kind": "evenPage"}));
                mi(ui, app, "Odd Page", "layout.break", json!({"kind": "oddPage"}));
            });
            menu_button(
                ui,
                app,
                crate::widgets::MenuButtonOptions::new("lineNumbers", Some("Line Numbers"), "Line Numbers", false, "layout.lineNumbers"),
                |ui, app| {
                    for (l, v) in [
                        ("None", "none"),
                        ("Continuous", "continuous"),
                        ("Restart Each Page", "restartPage"),
                        ("Restart Each Section", "restartSection"),
                    ] {
                        mi(ui, app, l, "layout.lineNumbers", json!({"value": v}));
                    }
                    ui.separator();
                    mi(ui, app, "Line Numbering Options…", "ui.dialog", json!({"name": "lineNumbers"}));
                },
            );
            let hy = app.session.doc.settings.auto_hyphenation;
            menu_button(
                ui,
                app,
                crate::widgets::MenuButtonOptions::new("hyphenation", Some("Hyphenation"), "Hyphenation", false, "layout.hyphenation"),
                |ui, app| {
                    mi(ui, app, if hy { "✓ Automatic" } else { "Automatic" }, "layout.hyphenation", json!({"value": true}));
                    mi(ui, app, if hy { "None" } else { "✓ None" }, "layout.hyphenation", json!({"value": false}));
                    mi(ui, app, "Manual…", "ui.dialog", json!({"name": "manualHyphenation"}));
                    ui.separator();
                    mi(ui, app, "Hyphenation Options…", "ui.dialog", json!({"name": "hyphenation"}));
                },
            );
        });
        let fit_resp = big(ui, app, "fitOnePage", "Fit\nOne Page", "layout.fitOnePage", json!({}), false);
        let fit_label = tl!("Fit\nOne Page").replace('\n', " ");
        fit_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fit_label.clone()));
    });
    group(ui, "Paragraph", Some("para.dialog"), app, |ui, app| {
        let rp = app.session.doc.para_at(&app.session.sel.focus).map(|_| wordcraft_engine::cmd::para::selection_para(&app.session));
        let Some(rp) = rp else { return };
        // #654: header + two rows of 20 px fields fit the content height above the group title
        // (1.5 pt between rows; 3 ran 2.5 pt into it); labels and fields sit on shared columns,
        // every field the same width.
        const FIELD: egui::Vec2 = egui::Vec2::new(64.0, 20.0);
        ui.spacing_mut().interact_size.y = FIELD.y;
        // NexusOffice WPS strip: a field is its line of text and the padding, whatever the height
        // asked for; a taller interface font (Windows) pushed the second row out of the strip. The
        // padding gives way, so two rows and the gap between them always fit.
        if crate::nexus_wps::compact(ui) {
            let line = ui.text_style_height(&egui::TextStyle::Button);
            let row = (crate::widgets::COMPACT_H - ROW_GAP) / 2.0 - 1.0;
            ui.spacing_mut().button_padding.y = ((row - line) / 2.0).clamp(0.0, 3.0);
        }
        // The gap before the Spacing column sits inside its cells: `add_space` in a grid moves the
        // next cell in release builds but trips a debug assertion.
        let spaced = |ui: &mut Ui, text: egui::RichText| {
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                ui.label(text);
            });
        };
        // NexusOffice WPS strip: two rows only, so each field is named by an icon (and its
        // tooltip) instead of a header row and a label.
        let compact = crate::nexus_wps::compact(ui);
        let ink = Tokens::get(ui.ctx());
        let field_label = |ui: &mut Ui, text: &str, icon: &str, tip: &str, gap: f32| {
            if compact {
                ui.horizontal(|ui| {
                    ui.add_space(gap);
                    let (r, resp) = ui.allocate_exact_size(vec2(18.0, FIELD.y), Sense::hover());
                    icons::paint(ui.painter(), r.shrink(1.0), icon, ink.icon, ink.accent);
                    resp.on_hover_text(tl!(tip));
                });
            } else if gap > 0.0 {
                spaced(ui, egui::RichText::new(tl!(text)).small());
            } else {
                ui.label(egui::RichText::new(tl!(text)).small());
            }
        };
        crate::rtl::Table::new("layout_para").columns(0).spacing(vec2(4.0, if compact { ROW_GAP } else { 1.5 })).min_row_height(FIELD.y).show(
            ui,
            |t| {
                if !compact {
                    t.row(|r| {
                        r.cell(|ui| ui.label(egui::RichText::new(tl!("Indent")).small().strong()));
                        r.cell(|ui| ui.label(""));
                        r.cell(|ui| spaced(ui, egui::RichText::new(tl!("Spacing")).small().strong()));
                    });
                }
                // Indents in the File › Options unit.
                let u = crate::options::unit();
                let k = u.pt_per_unit();
                let mut l = rp.indent_left / k;
                let mut b = rp.space_before;
                t.row(|r| {
                    r.cell(|ui| field_label(ui, "Left:", "indentLeft", "Indent Left", 0.0));
                    r.cell(|ui| {
                        if ui
                            .add_sized(FIELD, egui::DragValue::new(&mut l).speed(3.6 / k).range(-792.0 / k..=1584.0 / k).measure(u).max_decimals(2))
                            .changed()
                        {
                            let _ = app.run("para.indents", json!({"left": l * k}));
                        }
                    });
                    r.cell(|ui| field_label(ui, "Before:", "spaceBefore", "Spacing Before", 8.0));
                    r.cell(|ui| {
                        if ui
                            .add_sized(
                                FIELD,
                                crate::nexus_vi::regional(egui::DragValue::new(&mut b))
                                    .speed(1.0)
                                    .range(0.0..=1584.0)
                                    .suffix(format!(" {}", tl!("pt"))),
                            )
                            .changed()
                        {
                            let _ = app.run("para.spacing", json!({"before": b}));
                        }
                    });
                });
                let mut right = rp.indent_right / k;
                let mut a = rp.space_after;
                t.row(|r| {
                    r.cell(|ui| field_label(ui, "Right:", "indentRight", "Indent Right", 0.0));
                    r.cell(|ui| {
                        if ui
                            .add_sized(
                                FIELD,
                                egui::DragValue::new(&mut right).speed(3.6 / k).range(-792.0 / k..=1584.0 / k).measure(u).max_decimals(2),
                            )
                            .changed()
                        {
                            let _ = app.run("para.indents", json!({"right": right * k}));
                        }
                    });
                    r.cell(|ui| field_label(ui, "After:", "spaceAfter", "Spacing After", 8.0));
                    r.cell(|ui| {
                        if ui
                            .add_sized(
                                FIELD,
                                crate::nexus_vi::regional(egui::DragValue::new(&mut a))
                                    .speed(1.0)
                                    .range(0.0..=1584.0)
                                    .suffix(format!(" {}", tl!("pt"))),
                            )
                            .changed()
                        {
                            let _ = app.run("para.spacing", json!({"after": a}));
                        }
                    });
                });
            },
        );
    });
    group(ui, "Arrange", None, app, |ui, app| {
        big(ui, app, "position", "Position", "arrange.position", json!({}), false);
        wrap_menu(ui, app);
        stack(ui, |ui| {
            small(
                ui,
                app,
                "bringForward",
                Some("Bring Forward"),
                "Bring Forward",
                crate::widgets::ButtonAction::new("arrange.bringForward", json!({}), false),
            );
            small(
                ui,
                app,
                "sendBackward",
                Some("Send Backward"),
                "Send Backward",
                crate::widgets::ButtonAction::new("arrange.sendBackward", json!({}), false),
            );
            small(
                ui,
                app,
                "selectionPane",
                Some("Selection Pane"),
                "Selection Pane",
                crate::widgets::ButtonAction::new("arrange.selectionPane", json!({}), false),
            );
        });
        stack(ui, |ui| {
            align_menu(ui, app, None);
            group_menu(ui, app, None);
            rotate_menu(ui, app, None);
        });
    });
}
