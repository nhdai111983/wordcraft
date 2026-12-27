//! NexusOffice: the open chevron of the ribbon's lists, in place of the solid triangle, on the
//! lists of the dialogs and panes, so that every "opens a list" sign in the app is one shape.

use egui::style::WidgetVisuals;
use egui::{Rect, Shape, Stroke, Ui, vec2};

/// A small button that opens a menu, showing only the sign (the text "▾" is a speck in the
/// interface's font). `name` is what a screen reader says.
pub(crate) fn menu_button(ui: &mut Ui, name: &str, menu: impl FnOnce(&mut Ui)) {
    let r = egui::containers::menu::MenuButton::from_button(egui::Button::new("").min_size(vec2(24.0, 22.0))).ui(ui, menu).0;
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, r.enabled(), name));
    let visuals = *ui.style().interact(&r);
    chevron(ui, r.rect, &visuals, false);
}

/// Paints the sign in the space the list keeps for it. Pass it to `ComboBox::icon`.
pub(crate) fn chevron(ui: &Ui, rect: Rect, visuals: &WidgetVisuals, _open: bool) {
    let c = rect.center();
    let points = vec![c + vec2(-3.5, -1.75), c + vec2(0.0, 1.75), c + vec2(3.5, -1.75)];
    ui.painter().add(Shape::line(points, Stroke::new(1.3, visuals.fg_stroke.color)));
}
