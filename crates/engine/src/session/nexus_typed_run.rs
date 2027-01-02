//! NexusOffice: a Backspace over what was just typed belongs to the typing.
//!
//! A Vietnamese keyboard mends the syllable as it is typed: "Việt" arrives as `V i e`, Backspace,
//! `ê t`, two Backspaces, `ệt`. Were each Backspace an undo step, Undo would go back through the
//! half-made syllables; joined to the typing, it goes back where plain typing would.

use wordcraft_doc::Pos;

use super::{Selection, Session, Value};

/// The text typed in the open typing step: from `from` to byte `end` of the same paragraph, where the
/// caret was left.
#[derive(Clone, Debug)]
pub(super) struct TypedRun {
    from: Pos,
    end: usize,
    /// The document, and its undo steps so far: another step ends the run.
    document: u64,
    steps: u64,
}

/// How a command went, for [`Session::note_typed_run`].
pub(super) struct TypedStep {
    pub(super) done: bool,
    /// It began an undo step.
    pub(super) opened: bool,
    /// It was a Backspace joined to the typing.
    pub(super) taken_back: bool,
}

impl Session {
    /// The run, while the typing step is open and the caret is where typing left it.
    fn open_run(&self) -> Option<&TypedRun> {
        let at = &self.sel.focus;
        self.typed_run.as_ref().filter(|run| {
            self.typing_open
                && self.sel.is_collapsed()
                && (run.document, run.steps) == (self.document_id, self.undo_steps_so_far())
                && (at.story, &at.path, at.off) == (run.from.story, &run.from.path, run.end)
        })
    }

    /// Whether the command `id`, about to run, is a Backspace that takes back only text typed in the
    /// open typing step. Input methods group their own deletions.
    pub(super) fn backspace_joins_typing(&self, id: &str) -> bool {
        if id != "text.backspace" || self.ime_origin || self.column.is_some() || !self.also_selected.is_empty() {
            return false;
        }
        let Some((run, para)) = self.open_run().zip(self.doc.para_at(&self.sel.focus)) else { return false };
        run.end > run.from.off && para.backspace_from(run.end) >= run.from.off
    }

    /// After typing (`text.insert`) or a joined Backspace: what the open step has typed now. Any other
    /// command leaves the run as it is, which then no longer fits.
    pub(super) fn note_typed_run(&mut self, id: &str, params: &Value, step: TypedStep, before: &Selection) {
        if !step.done || !(step.taken_back || id == "text.insert") {
            return;
        }
        let run = self.typed_run.take();
        let at = self.sel.focus.clone();
        if !self.typing_open || !self.sel.is_collapsed() {
            return;
        }
        let from = match run {
            _ if step.opened => self.typed_start(&at, params),
            Some(run) if before.is_collapsed() && before.focus.path == run.from.path && before.focus.off == run.end => Some(run.from),
            _ => None,
        };
        let Some(from) = from.filter(|from| (from.story, &from.path) == (at.story, &at.path) && from.off <= at.off) else { return };
        // All of it taken back: Undo has nothing to show for the step, and typing on begins it again.
        if step.taken_back && from.off == at.off && self.drop_empty_step() {
            return;
        }
        self.typed_run = Some(TypedRun { from, end: at.off, document: self.document_id, steps: self.undo_steps_so_far() });
    }

    /// Where the text just inserted before the caret `at` begins; `None` when it isn't there as typed.
    fn typed_start(&self, at: &Pos, params: &Value) -> Option<Pos> {
        let typed = params.get("text").and_then(Value::as_str)?;
        let before = self.doc.para_at(at)?.text.get(..at.off)?;
        let len = if before.ends_with(typed) {
            typed.len()
        } else if typed.chars().count() == 1 {
            // A quotation mark is typed straight and comes out curly.
            before.chars().next_back()?.len_utf8()
        } else {
            return None;
        };
        Some(Pos { off: at.off.checked_sub(len)?, ..at.clone() })
    }

    /// Takes the newest step off when the document is as it was before it.
    fn drop_empty_step(&mut self) -> bool {
        let same = self.history.last().is_some_and(|step| {
            step.doc.same_content(&self.doc) && step.sel == self.sel && step.pending == self.pending && step.column == self.column
        });
        if same {
            self.drop_last_undo_step();
            self.typing_open = false;
            self.join_anchor = false;
        }
        same
    }
}
