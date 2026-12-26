//! NexusOffice: Home › Numbering › Set Numbering Value: a list that goes on from the one before it,
//! and what the dialog shows (`para.setNumberingValue` and `para.restartNumbering` start one again).

use std::sync::Arc;

use serde_json::{Value, json};
use wordcraft_doc::numbering::Counters;
use wordcraft_doc::props::NumRef;
use wordcraft_doc::{Path, StoryRef};

use crate::{CmdError, CmdResult, CommandSpec, Session};

/// Why a list has nothing to go on from.
const NOTHING_ABOVE: &str = "no list of this kind above to go on from";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("para.continueNumbering", "Continue Numbering", "Home › Paragraph › Numbering", continue_numbering)
            .when(|s| previous_list(s).is_none().then_some(NOTHING_ABOVE)),
    ]
}

/// The list the caret is in: its paragraph's number reference, a real list (not "no number").
fn list_at(s: &Session) -> Option<NumRef> {
    s.doc.para_at(&s.sel.focus)?.props.numbering.filter(|n| n.num != 0)
}

/// The nearest list above the caret's list that shows the same kind of number at its level
/// ("1.", "a)"), but is counted on its own.
fn previous_list(s: &Session) -> Option<u32> {
    let here = list_at(s)?;
    let kind = |num: u32| s.doc.numbering.level(num, here.level).map(|l| (l.format, l.text.clone()));
    let wanted = kind(here.num)?;
    let story = s.sel.focus.story;
    let above = s.doc.para_paths(story).into_iter().take_while(|p| *p < s.sel.focus.path);
    let list = above.filter_map(|p| s.doc.para(story, &p)?.props.numbering).filter(|n| n.num != 0 && n.num != here.num);
    list.filter(|n| kind(n.num).is_some_and(|k| k == wanted)).last().map(|n| n.num)
}

/// The caret's paragraph and the ones after it in its list join the list above, numbered on.
fn continue_numbering(s: &mut Session, _: &Value) -> CmdResult {
    let here = list_at(s).ok_or_else(|| CmdError::Failed("not in a numbered list".into()))?;
    let to = previous_list(s).ok_or_else(|| CmdError::Failed(NOTHING_ABOVE.into()))?;
    let (story, from) = (s.sel.focus.story, s.sel.focus.path.clone());
    let mut joined = 0;
    for path in s.doc.para_paths(story).into_iter().filter(|p| *p >= from) {
        let Some(n) = s.doc.para(story, &path).and_then(|p| p.props.numbering).filter(|n| n.num == here.num) else { continue };
        let para = s.doc.para_mut(story, &path)?;
        para.props.numbering = Some(NumRef { num: to, level: n.level });
        para.touch();
        joined += 1;
    }
    Ok(json!({"paragraphs": joined}))
}

/// What Set Numbering Value starts from: the number the caret's paragraph has, and whether the
/// list can go on from one above. `None` outside a numbered list (bullets have no value).
pub fn state(s: &Session) -> Option<(u32, bool)> {
    let here = list_at(s)?;
    if s.doc.numbering.level(here.num, here.level)?.format == wordcraft_doc::section::NumFormat::Bullet {
        return None;
    }
    Some((value_at(s, s.sel.focus.story, &s.sel.focus.path, here)?, previous_list(s).is_some()))
}

/// The value counted for the list paragraph at `path`.
fn value_at(s: &Session, story: StoryRef, path: &Path, here: NumRef) -> Option<u32> {
    let mut counters = Counters::default();
    let numbering: &Arc<_> = &s.doc.numbering;
    for p in s.doc.para_paths(story) {
        let n = s.doc.para(story, &p).and_then(|x| x.props.numbering).filter(|n| n.num != 0);
        if let Some(n) = n {
            counters.next_label(numbering, n.num, n.level);
        }
        if p == *path {
            return counters.values(numbering, here.num)?.get(here.level as usize).copied();
        }
    }
    None
}

#[cfg(test)]
mod tests;
