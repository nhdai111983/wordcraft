//! NexusOffice: dialogs in a window narrower than they are (a phone, a small browser tab).
//!
//! A dialog is laid out for a desktop window and egui lets it run past both sides of a narrower
//! one. [`body`] keeps what is inside a dialog's frame to the room the window has: text wraps to
//! it, and content that is still wider or taller scrolls. Where there is room nothing changes.

use egui::{Context, Id, ScrollArea, Ui, vec2};

/// The least space left between a dialog and each side of a narrow window.
const EDGE: f32 = 8.0;
/// Below this width of the window a dialog keeps [`EDGE`] around it; wider ones let it be dragged
/// to the very edge.
const NARROW: f32 = 600.0;
/// The height around a dialog's body: its title bar, its margins and some of the window.
const AROUND: f32 = 110.0;
const LEAST_HEIGHT: f32 = 160.0;

/// The widest a dialog's body can be with the dialog clear of the window's sides.
pub(crate) fn room(ctx: &Context) -> f32 {
    let frame = f32::from(crate::theme::DIALOG_MARGIN) + ctx.global_style().visuals.window_stroke.width;
    (ctx.content_rect().width() - 2.0 * (EDGE + frame)).max(0.0)
}

/// Keeps `window` clear of the sides of a narrow window.
pub(crate) fn clear_of_sides<'a>(ctx: &Context, window: egui::Window<'a>) -> egui::Window<'a> {
    let screen = ctx.content_rect();
    if screen.width() < NARROW { window.constrain_to(screen.shrink(EDGE)) } else { window }
}

/// Makes `ui` `width` wide, or as wide as the window has room for.
pub(crate) fn set_width(ui: &mut Ui, width: f32) {
    ui.set_width(width.min(room(ui.ctx())));
}

/// Draws the body of the dialog `id`, in a scroll area when the last frame's body was wider or
/// taller than the window has room for.
pub(crate) fn body<R>(ui: &mut Ui, id: Id, add: impl FnOnce(&mut Ui) -> R) -> R {
    let most = vec2(room(ui.ctx()), (ui.ctx().content_rect().height() - AROUND).max(LEAST_HEIGHT));
    let key = id.with("body_size");
    let last = ui.data(|d| d.get_temp::<egui::Vec2>(key)).unwrap_or_default();
    let over = [last.x > most.x + 0.5, last.y > most.y];
    let content = |ui: &mut Ui| {
        if ui.max_rect().width() > most.x {
            ui.set_max_width(most.x);
        }
        let from = ui.cursor().min.y;
        let r = add(ui);
        let size = vec2(ui.min_rect().width(), ui.min_rect().max.y - from);
        ui.data_mut(|d| d.insert_temp(key, size));
        // The frame that finds out is laid out again before anyone sees it.
        if size.x > most.x + 0.5 && !over[0] {
            ui.ctx().request_discard("a dialog wider than the window scrolls");
        }
        r
    };
    if over == [false, false] {
        return content(ui);
    }
    ScrollArea::new(over).id_salt(key).max_width(most.x).max_height(most.y).auto_shrink([true, true]).show(ui, content).inner
}
