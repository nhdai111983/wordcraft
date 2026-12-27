//! NexusOffice: View › Split, two places of one document in one window (`view.split`).
//!
//! Each half is the whole canvas with its own scroll position ([`crate::canvas::CanvasState`]); the
//! document, its selection and its undo history are the window's, as in any other view. One half at
//! a time is the live one, `app.canvas`: it has the caret, the keyboard and the input method. The
//! other is drawn by lending its state to `app.canvas`; a click there makes it the live one.

use egui::{CursorIcon, Rect, Sense, Stroke, Ui, UiBuilder, pos2};

use crate::WordApp;
use crate::canvas::{self, CanvasState};
use crate::theme::Tokens;

/// Height of the bar between the halves: drag it to share the window out, double-click it to go
/// back to one view.
const BAR_H: f32 = 8.0;
/// Neither half gets lower than this, so its page and scroll bar stay usable.
const MIN_H: f32 = 90.0;

/// A split window: the half that is not live, and how the window is shared.
pub(crate) struct Split {
    other: Box<CanvasState>,
    /// Which half `app.canvas` is: 0 the upper one, 1 the lower.
    live: usize,
    /// The upper half's share of the height.
    share: f32,
    /// The document that was split; another one shown in this window is not split.
    document: u64,
}

/// `view.split`: splits the window, or goes back to one view, the live half's.
pub(crate) fn toggle(app: &mut WordApp) {
    let at = app.canvas.scroll_offset;
    app.canvas.scroll_request = Some(at);
    let was = on(app);
    app.split = None;
    if !was {
        // The new half starts at the same place: the reader scrolls it where they want.
        let other = app.canvas.split_half();
        app.split = Some(Split { other: Box::new(other), live: 0, share: 0.5, document: app.session.document_id() });
    }
}

fn lower_id() -> egui::Id {
    egui::Id::unique("nexus_split_lower")
}

/// Whether the canvas being drawn is the lower half, which needs an identity of its own.
pub(crate) fn lower_half(ui: &Ui) -> bool {
    ui.data(|d| d.get_temp::<bool>(lower_id())).unwrap_or(false)
}

/// Whether the window is split now.
pub(crate) fn on(app: &WordApp) -> bool {
    app.split.as_ref().is_some_and(|s| s.document == app.session.document_id())
}

/// The document's pages: one canvas, or the two halves.
pub(crate) fn show(app: &mut WordApp, ui: &mut Ui) {
    let full = ui.available_rect_before_wrap();
    // Read Mode turns columns, and a window too low for two halves shows the live one.
    if !on(app) || app.session.view.read_columns() || full.height() < 2.0 * MIN_H + BAR_H {
        canvas::show(app, ui);
        return;
    }
    let Some(mut split) = app.split.take() else { return };
    let room = full.height() - BAR_H;
    let top_h = (room * split.share).clamp(MIN_H, room - MIN_H);
    let bar = Rect::from_min_max(pos2(full.min.x, full.min.y + top_h), pos2(full.max.x, full.min.y + top_h + BAR_H));
    let halves = [Rect::from_min_max(full.min, pos2(full.max.x, bar.min.y)), Rect::from_min_max(pos2(full.min.x, bar.max.y), full.max)];
    let mut taken = None;
    for (i, rect) in halves.into_iter().enumerate() {
        let mut half = ui.new_child(UiBuilder::new().id_salt(("nexus_split", i)).max_rect(rect));
        half.set_clip_rect(rect.intersect(ui.clip_rect()));
        ui.data_mut(|d| d.insert_temp(lower_id(), i == 1));
        if i == split.live {
            canvas::show(app, &mut half);
        } else {
            std::mem::swap(&mut app.canvas, &mut *split.other);
            canvas::show(app, &mut half);
            // It clears its `passive` when a click or a drag starts in it.
            if !app.canvas.passive {
                taken = Some(i);
            }
            std::mem::swap(&mut app.canvas, &mut *split.other);
        }
    }
    ui.data_mut(|d| d.remove::<bool>(lower_id()));
    if let Some(i) = taken {
        std::mem::swap(&mut app.canvas, &mut *split.other);
        split.live = i;
        split.other.passive = true;
        split.other.focused = false;
        split.other.cancel_text_drag();
        // What belongs to the user rather than to a view follows them.
        app.canvas.last_highlight.clone_from(&split.other.last_highlight);
        app.canvas.last_font_color.clone_from(&split.other.last_font_color);
        app.canvas.last_shading.clone_from(&split.other.last_shading);
        ui.ctx().request_repaint();
    }
    let t = Tokens::get(ui.ctx());
    let resp = ui.interact(bar, ui.scope_id().with("nexus_split_bar"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeVertical);
    let name = tl!("Split bar");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Splitter, true, name));
    ui.painter().rect_filled(bar, 0.0, if resp.hovered() || resp.dragged() { t.border_strong } else { t.border });
    let c = bar.center();
    ui.painter().line_segment([pos2(c.x - 14.0, c.y), pos2(c.x + 14.0, c.y)], Stroke::new(2.0, t.text_dim));
    if resp.dragged()
        && let Some(p) = resp.interact_pointer_pos()
    {
        split.share = ((p.y - BAR_H / 2.0 - full.min.y) / room).clamp(0.0, 1.0);
    }
    let closed = resp.double_clicked();
    let resp = resp.on_hover_text(tl!("Drag to resize; double-click to remove the split"));
    app.split = Some(split);
    if closed || resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Delete)) {
        toggle(app);
    }
}

#[cfg(test)]
mod tests {
    use egui::vec2;
    use egui_kittest::Harness;
    use serde_json::json;

    use super::*;

    /// A document of a few pages in the NexusOffice layout.
    fn harness() -> Harness<'static, WordApp> {
        let mut s = wordcraft_engine::Session::new(wordcraft_doc::Document::default());
        for i in 0..160 {
            s.run("text.insert", &json!({"text": format!("Dòng {i}")})).unwrap();
            s.run("text.newParagraph", &json!({})).unwrap();
        }
        s.run("caret.docStart", &json!({})).unwrap();
        let mut a = WordApp::new(s, crate::Services::default());
        a.wps = true;
        a.embedded = true;
        let mut h = Harness::builder().with_size(vec2(1200.0, 900.0)).build_ui_state(
            |ui, app: &mut WordApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            a,
        );
        h.run_steps(8);
        h
    }

    fn click(h: &mut Harness<'_, WordApp>, at: egui::Pos2) {
        h.hover_at(at);
        h.run_steps(1);
        h.drag_at(at);
        h.run_steps(1);
        h.drop_at(at);
        h.run_steps(3);
    }

    /// The two halves scroll apart, a click in the lower one puts the caret there and typing goes
    /// into the document both show; the command again goes back to one view.
    #[test]
    fn the_halves_scroll_apart_and_edit_one_document() {
        let mut h = harness();
        h.state_mut().run("view.split", json!({})).unwrap();
        h.run_steps(4);
        assert!(on(h.state()));
        // Scroll the lower half only.
        let lower = pos2(600.0, 760.0);
        h.hover_at(lower);
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -260.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Default::default(),
        });
        h.run_steps(60);
        let (upper_at, lower_at) = (h.state().canvas.scroll_offset.y, h.state().split.as_ref().unwrap().other.scroll_offset.y);
        assert!(lower_at > upper_at + 200.0, "upper {upper_at}, lower {lower_at}");
        // A click there makes it the live half, with the caret in it.
        let before = h.state().session.sel.focus.clone();
        click(&mut h, lower);
        assert_eq!(h.state().split.as_ref().unwrap().live, 1);
        assert_ne!(h.state().session.sel.focus, before, "the caret moved to the place clicked");
        assert!(h.state().canvas.focused);
        assert!((h.state().canvas.scroll_offset.y - lower_at).abs() < 40.0, "it stays where it was scrolled");
        h.event(egui::Event::Text("Ấ".into()));
        h.run_steps(3);
        assert!(h.state().session.doc.plain_text(wordcraft_doc::StoryRef::Body).contains('Ấ'));
        assert!(h.state().split.as_ref().unwrap().other.scroll_offset.y < 40.0, "the upper half did not follow the caret");
        h.state_mut().run("view.split", json!({})).unwrap();
        h.run_steps(3);
        assert!(!on(h.state()));
        assert!((h.state().canvas.scroll_offset.y - lower_at).abs() < 40.0, "the live half's place is kept");
    }
}
