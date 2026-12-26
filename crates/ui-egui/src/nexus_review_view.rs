//! NexusOffice: Review › Display for Review, the button's label and its four views
//! (`review.markup`; the engine side is `wordcraft_engine::cmd::nexus_review_view`).

use serde_json::json;
use wordcraft_engine::Session;

use crate::WordApp;
use crate::ribbon::mi_check;

/// The views in the order the menu lists them: `review.markup`'s value and the name.
const VIEWS: [(&str, &str); 4] = [("simple", "Simple Markup"), ("all", "All Markup"), ("noMarkup", "No Markup"), ("original", "Original")];

/// The view shown now, as the button names it.
pub(crate) fn label(s: &Session) -> &'static str {
    let now = s.review_view();
    VIEWS.iter().find(|(v, _)| *v == now).map_or("All Markup", |(_, name)| name)
}

/// The menu: the view shown now is ticked.
pub(crate) fn items(ui: &mut egui::Ui, app: &mut WordApp) {
    let now = app.session.review_view();
    for (value, name) in VIEWS {
        mi_check(ui, app, name, value == now, "review.markup", json!({"value": value}));
    }
}
