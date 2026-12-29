//! NexusOffice: the sides in Borders and Shading, as buttons around the preview, each with a
//! picture of its edge.

use egui::{Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

use super::dialogs_para::{BETWEEN, BOTTOM, LEFT, RIGHT, TOP};
use crate::theme::Tokens;

const SIZE: f32 = 26.0;
/// The preview's height, which the buttons at its left are spread over.
const PREVIEW_H: f32 = 120.0;

/// The preview, drawn by `preview`, with a button for each side that is `on`: the top, the line
/// between and the bottom beside it, the left and the right under it. Returns the side clicked.
pub(super) fn around(ui: &mut Ui, on: &[bool], between: bool, preview: impl FnOnce(&mut Ui) -> Option<usize>) -> Option<usize> {
    let mut clicked = None;
    let mut side = |ui: &mut Ui, side: usize, name: &str| {
        if button(ui, side, on.get(side).copied().unwrap_or(false), tl!(name)) {
            clicked = Some(side);
        }
    };
    let mut picked = None;
    crate::rtl::horizontal_top(ui, |ui| {
        crate::rtl::vertical(ui, |ui| {
            let buttons = if between { 3.0 } else { 2.0 };
            ui.spacing_mut().item_spacing.y = (PREVIEW_H - buttons * SIZE) / (buttons - 1.0);
            side(ui, TOP, "Top");
            if between {
                side(ui, BETWEEN, "Between");
            }
            side(ui, BOTTOM, "Bottom");
        });
        crate::rtl::vertical(ui, |ui| {
            picked = preview(ui);
            ui.horizontal(|ui| {
                side(ui, LEFT, "Left");
                side(ui, RIGHT, "Right");
            });
        });
    });
    clicked.or(picked)
}

/// A toggle with a small page: its outline faint, the button's own edge drawn strong.
fn button(ui: &mut Ui, side: usize, on: bool, name: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(SIZE, SIZE), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    if ui.is_rect_visible(rect) {
        let t = Tokens::get(ui.ctx());
        let look = ui.style().interact_selectable(&response, on);
        let painter = ui.painter();
        let edge = if on { t.accent } else { look.bg_stroke.color };
        painter.rect(rect, 4.0, look.weak_bg_fill, Stroke::new(1.0, edge), StrokeKind::Inside);
        let page = Rect::from_center_size(rect.center(), vec2(14.0, 14.0));
        let corners = [page.left_top(), page.right_top(), page.right_bottom(), page.left_bottom(), page.left_top()];
        painter.extend(Shape::dashed_line(&corners, Stroke::new(1.0, t.text_dim), 1.0, 2.0));
        let line = match side {
            TOP => [page.left_top(), page.right_top()],
            BOTTOM => [page.left_bottom(), page.right_bottom()],
            LEFT => [page.left_top(), page.left_bottom()],
            RIGHT => [page.right_top(), page.right_bottom()],
            _ => [pos2(page.left(), page.center().y), pos2(page.right(), page.center().y)],
        };
        painter.line_segment(line, Stroke::new(2.5, look.fg_stroke.color));
    }
    response.on_hover_text(name).clicked()
}
