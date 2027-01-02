//! NexusOffice: a syllable mended while it is typed belongs to one typing step.
//!
//! A Vietnamese keyboard corrects the syllable with Backspace and new letters: "Việt" arrives as
//! `V i e`, Backspace, `ê t`, two Backspaces, `ệt`. Undo would go back through the half-made syllables,
//! so when typing goes on after a few Backspaces over just-typed text, those and the new text join the
//! typing step before them. Until then a Backspace is a step of its own: Undo right after it brings back
//! what it took.

use wordcraft_doc::Pos;

use super::{Selection, Session, Value};

/// The most Backspaces that mend a syllable: the longest Vietnamese one has seven letters.
const MOST: usize = 8;

/// The text typed in the newest typing step: from `from` to byte `end` of the same paragraph, where the
/// caret was left.
#[derive(Clone, Debug)]
pub(super) struct TypedRun {
    from: Pos,
    end: usize,
    /// How many Backspaces came after the typing, each an undo step of its own.
    taken: usize,
    /// The document, and its undo steps so far: any other step ends the run.
    document: u64,
    steps: u64,
}

/// How a command went, for [`Session::note_typed_run`].
pub(super) struct TypedStep {
    pub(super) done: bool,
    /// It began an undo step.
    pub(super) opened: bool,
    pub(super) mutates: bool,
}

impl Session {
    /// Before the command `id` takes its undo step: typing that goes on after Backspaces over the text
    /// just typed opens that typing's step again, and the Backspaces' own steps go. A run that `id` can't
    /// go on ends. `joined`: the command joins the step before it anyway (an input method's commit).
    pub(super) fn resume_typed_run(&mut self, id: &str, joined: bool) {
        if !matches!(id, "text.insert" | "text.backspace") {
            return;
        }
        let Some(taken) = self.typed_run_here().filter(|_| !joined && !self.ime_origin) else {
            self.typed_run = None;
            return;
        };
        if id == "text.insert" && taken > 0 && self.history.len() > taken {
            self.history.truncate(self.history.len() - taken);
            self.typing_open = true;
        }
    }

    /// The Backspaces since the typing, when the caret is where they or the typing left it and nothing
    /// else happened since.
    fn typed_run_here(&self) -> Option<usize> {
        let at = &self.sel.focus;
        let run = self.typed_run.as_ref()?;
        let here = self.sel.is_collapsed()
            && self.column.is_none()
            && self.also_selected.is_empty()
            && (self.typing_open || run.taken > 0)
            && (run.document, run.steps) == (self.document_id, self.undo_steps_so_far())
            && (at.story, &at.path, at.off) == (run.from.story, &run.from.path, run.end);
        here.then_some(run.taken)
    }

    /// After a command: what the newest typing step has typed now, and the Backspaces after it.
    pub(super) fn note_typed_run(&mut self, id: &str, params: &Value, step: TypedStep, before: &Selection) {
        let edit = matches!(id, "text.insert" | "text.backspace");
        if !edit && !step.mutates && !["caret.", "select.", "edit."].iter().any(|group| id.starts_with(group)) {
            return;
        }
        let run = self.typed_run.take();
        if !edit || !step.done || !self.sel.is_collapsed() {
            return;
        }
        let at = self.sel.focus.clone();
        let next = if id == "text.backspace" {
            run.filter(|run| step.opened && run.taken < MOST && at.off < run.end).map(|run| (run.from, run.taken + 1))
        } else if !self.typing_open {
            // An automatic change after the typing took a step of its own.
            None
        } else if step.opened {
            self.typed_start(&at, params).map(|from| (from, 0))
        } else {
            run.filter(|run| before.is_collapsed() && before.focus.off == run.end).map(|run| (run.from, 0))
        };
        let Some((from, taken)) = next else { return };
        if (from.story, &from.path) == (at.story, &at.path) && from.off <= at.off {
            self.typed_run = Some(TypedRun { from, end: at.off, taken, document: self.document_id, steps: self.undo_steps_so_far() });
        }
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
}
