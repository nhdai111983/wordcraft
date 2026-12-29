//! NexusOffice: what gives way on the Home strip of the WPS layout when the window is too narrow
//! for all of it. After the font, styles are what people use most, so the gallery keeps at least
//! three samples while the rarer groups step back: Voice (and Editor after it) into the "…" menu,
//! then Find and Replace and Select into two small rows, then Paragraph Tools into one icon. Only
//! when that isn't enough does the strip fold its groups as every other tab does.

use egui::{Context, Id, Ui};

/// The fewest samples the gallery shows while the groups after it step back.
pub(crate) const LEAST_STYLES: usize = 3;

/// How far the rarer groups have stepped back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Step {
    /// Everything as wide as it likes.
    #[default]
    Whole,
    /// Voice and what follows it are in the "…" menu.
    VoiceInMenu,
    /// And Editing is two small rows.
    SmallEditing,
    /// And Paragraph Tools is an icon.
    SmallTools,
}

const STEPS: [Step; 4] = [Step::Whole, Step::VoiceInMenu, Step::SmallEditing, Step::SmallTools];

/// The widths of the strip's parts; 0 when one hasn't been drawn that way yet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Widths {
    /// The groups that don't change: Clipboard, Font, Paragraph and any the person added.
    pub fixed: f32,
    /// Paragraph Tools and Editing, whole and small.
    pub tools: [f32; 2],
    pub editing: [f32; 2],
    /// Voice and the groups after it.
    pub tail: f32,
    /// The gallery's room for [`LEAST_STYLES`] samples and at its widest, and what is around it.
    pub gallery: [f32; 2],
    pub around: f32,
}

/// The first step at which the gallery has room for its least samples in `room` points, and the
/// room it then has; `more` points go to the "…" button when something is in its menu. `None` when
/// even the last step is too wide.
pub(crate) fn plan(w: &Widths, room: f32, more: f32) -> Option<(Step, f32)> {
    let [least, most] = w.gallery;
    STEPS.into_iter().find_map(|step| {
        let tail = if step >= Step::VoiceInMenu { more } else { w.tail };
        let editing = w.editing[usize::from(step >= Step::SmallEditing)];
        let tools = w.tools[usize::from(step >= Step::SmallTools)];
        let left = room - w.fixed - tail - editing - tools - w.around;
        (left >= least).then(|| (step, left.min(most.max(least))))
    })
}

/// What the strip being drawn asks of the Home groups.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn {
    step: Step,
    gallery: f32,
}

fn drawn_id() -> Id {
    Id::unique("nexus_home_strip.drawn")
}

/// Runs `draw` with the Home groups drawn at `plan`; `None` leaves them as they are.
pub(crate) fn with_plan<R>(ctx: &Context, plan: Option<(Step, f32)>, draw: impl FnOnce() -> R) -> R {
    if let Some((step, gallery)) = plan {
        ctx.data_mut(|d| d.insert_temp(drawn_id(), Drawn { step, gallery }));
    }
    let r = draw();
    ctx.data_mut(|d| d.remove::<Drawn>(drawn_id()));
    r
}

/// The step the group being drawn has to keep to.
pub(crate) fn step(ui: &Ui) -> Step {
    ui.data(|d| d.get_temp::<Drawn>(drawn_id())).map_or(Step::Whole, |d| d.step)
}

/// The gallery's room: what the strip gives it, or `most`. Its `tiles` (2 points apart) are made
/// narrower where that is needed for [`LEAST_STYLES`] of them to show, down to `narrow`.
pub(crate) fn gallery_room(ui: &Ui, tiles: &mut [f32], narrow: f32, most: f32) -> f32 {
    let least = LEAST_STYLES as f32 * (narrow + 2.0);
    let room = ui.data_mut(|d| {
        d.insert_temp(gallery_id(), [least, most]);
        d.get_temp::<Drawn>(drawn_id()).map_or(most, |g| g.gallery.clamp(least, most))
    });
    for w in tiles {
        *w = w.min(room / LEAST_STYLES as f32 - 2.0);
    }
    room
}

fn gallery_id() -> Id {
    Id::unique("nexus_home_strip.gallery")
}

/// The gallery's least and most room, as its last drawing said.
pub(crate) fn gallery_sizes(ctx: &Context) -> [f32; 2] {
    ctx.data(|d| d.get_temp(gallery_id())).unwrap_or_default()
}

#[cfg(test)]
mod tests;
