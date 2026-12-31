//! NexusOffice: a save that failed, said in full. The status bar has room for the beginning of the
//! sentence only, and what to do next is at its end; so while the bar shows it cut short, all of
//! it is in a box just above.

use egui::{Align2, Rect, Stroke, pos2, vec2};

use crate::WordApp;
use crate::theme::{Tokens, TypeRung};

/// The widest the box gets, and what it keeps clear of the window's sides and the bar.
const WIDEST: f32 = 460.0;
const BESIDE: f32 = 12.0;
const PAD: egui::Vec2 = vec2(12.0, 10.0);

impl WordApp {
    /// Says on the status bar that a save failed with `e`. What a person can act on stays long
    /// enough to be read; anything else is said as before.
    pub(crate) fn status_failed_save(&mut self, e: &str) {
        match crate::i18n::save_failed(None, e) {
            Some(said) => self.status_long(said),
            None => self.status_error(e),
        }
    }
}

/// The box with the whole of `message`, which the bar at `bar` shows from `left` cut short, when it
/// tells of a save. It is only painted: pointer and keyboard go on to the document, and a screen
/// reader has the whole sentence from the bar's live text.
pub(crate) fn show_whole(ctx: &egui::Context, message: &str, left: f32, bar: Rect) {
    if !crate::i18n::is_failed_save(message) {
        return;
    }
    let t = Tokens::get(ctx);
    let window = ctx.content_rect().shrink2(vec2(BESIDE, 0.0));
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("nexus_failed_save")));
    let width = WIDEST.min(window.width()) - 2.0 * PAD.x;
    let text = painter.layout(message.to_owned(), TypeRung::Chrome.regular(), t.text, width);
    let size = text.size() + 2.0 * PAD;
    let left = left.min(window.right() - size.x).max(window.left());
    let area = Rect::from_min_size(pos2(left, bar.top() - 6.0 - size.y), size);
    painter.rect(area, 6.0, t.menu, Stroke::new(1.0, t.border_strong), egui::StrokeKind::Inside);
    // Not by colour alone: the sentence begins with what went wrong.
    let edge = Rect::from_min_max(area.min + vec2(0.0, 6.0), pos2(area.left() + 3.0, area.bottom() - 6.0));
    painter.rect_filled(edge, 1.5, t.red);
    let at = Align2::LEFT_TOP.anchor_size(area.min + PAD, text.size()).min;
    painter.galley(at, text, t.text);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, catalogs_embedded, set_current};

    /// The texts painted, each with where.
    fn painted(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Text(text) => out.push((text.galley.text().to_owned(), text.visual_bounding_rect())),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| painted(shape, out)),
            _ => {}
        }
    }

    /// What to do next is on the screen in a window of any usual width, above the bar, and all of it
    /// is what a screen reader says.
    #[test]
    fn a_failed_save_can_be_read_to_its_end() {
        if !catalogs_embedded() {
            return;
        }
        let Some(vi) = Lang::from_code("vi") else { panic!("the Vietnamese catalog is embedded") };
        set_current(vi);
        let session = wordcraft_engine::Session::new(wordcraft_doc::Document::from_text("Nội dung"));
        let mut app = WordApp::new(session, crate::Services::default());
        let gone = std::env::temp_dir().join(format!("nexus-no-such-{}", std::process::id())).join("Báo cáo doanh thu tháng 12.docx");
        assert!(app.run("file.save", serde_json::json!({"path": gone.to_string_lossy()})).is_err());
        let said = app.status_msg.as_ref().map(|(said, _)| said.clone()).unwrap_or_default();
        for width in [900.0, 1366.0] {
            let ctx = egui::Context::default();
            crate::theme::install_fonts(&ctx);
            crate::theme::apply(&ctx, crate::theme::Appearance::Light);
            ctx.enable_accesskit();
            let window = Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 768.0));
            let input = || egui::RawInput { screen_rect: Some(window), ..Default::default() };
            ctx.run_ui(input(), |_| {}).drop_without_applying_deltas();
            let mut out = ctx.run_ui(input(), |ui| crate::chrome::status_bar(&mut app, ui));
            out.textures_delta.clear();
            let mut texts = Vec::new();
            out.shapes.iter().for_each(|clipped| painted(&clipped.shape, &mut texts));
            let whole = texts.iter().find(|(text, _)| *text == said).unwrap_or_else(|| panic!("all of it is shown at {width}: {texts:?}"));
            assert!(window.contains_rect(whole.1) && whole.1.bottom() < window.bottom() - 26.0, "inside, above the bar: {:?}", whole.1);
            let nodes = out.platform_output.accesskit_update.take().map(|update| update.nodes).unwrap_or_default();
            let heard = nodes.iter().filter(|(_, node)| node.value() == Some(&said)).count();
            assert_eq!(heard, 1, "a screen reader says it whole, once");
        }
        // Anything else the bar cuts short stays in its tip.
        app.status("x".repeat(400));
        set_current(Lang::EN);
        assert!(!crate::i18n::is_failed_save(&"x".repeat(400)));
    }
}
