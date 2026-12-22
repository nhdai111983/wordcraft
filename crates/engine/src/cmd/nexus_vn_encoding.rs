//! NexusOffice: Review › Language › Convert Vietnamese Encoding (`tools.vietnameseEncoding`).
//!
//! Text typed in the old TCVN3 (`.VnTime`…) or VNI (`VNI-Times`…) fonts becomes Unicode text in
//! the matching Unicode font (Times New Roman, Arial…), so it reads right on any computer. By
//! default every run whose font names a legacy encoding is converted, in every part of the
//! document, and styles that use such a font get the Unicode one. With `from` the encoding is
//! given and the selection is converted whatever its font (text typed in a legacy encoding but
//! shown in another font). Formatting stays; the whole change is one undo step.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use wordcraft_doc::para::OBJ;
use wordcraft_doc::props::CharProps;
use wordcraft_doc::{Path, Pos, StoryRef};

use crate::nexus_vn_legacy::{Legacy, legacy_of_font, to_unicode, unicode_font_for};
use crate::nexus_vn_reading::{Reading, Votes, reading};
use crate::{CmdError, CmdResult, CommandSpec, Session, p};

/// The command id.
pub const ID: &str = "tools.vietnameseEncoding";

/// Most paragraphs one run looks at.
const MAX_PARAS: usize = 200_000;

pub fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec::new(ID, "Convert Vietnamese Encoding", "Review › Language", convert).params(
        r#"{"from"?: "auto" | "tcvn3" | "vni", "font"?: name} → {"runs": n, "paragraphs": n, "styles": n, "skipped": n, "fonts": {old: new}}: text in TCVN3 (.Vn… fonts, .Vn…H in capitals) or VNI (VNI-… fonts) becomes Unicode in the matching Unicode font (or `font`). "auto" (the default) converts every run in a legacy font in the whole document and the styles that use one; "tcvn3" or "vni" converts the selection whatever its font. Text that already holds Unicode Vietnamese is left alone (counted in "skipped"). One undo step."#,
    )]
}

/// Whether some text of `doc` is in a TCVN3 or VNI font: worth offering Convert Encoding when
/// the document opens. Looks at no more than [`MAX_PARAS`] paragraphs.
pub fn has_legacy_text(doc: &wordcraft_doc::Document) -> bool {
    doc.shown_stories()
        .into_iter()
        .flat_map(|story| doc.para_paths(story).into_iter().map(move |path| (story, path)))
        .take(MAX_PARAS)
        .filter_map(|(story, path)| doc.para(story, &path))
        .any(|p| {
            p.run_ranges().any(|(r, c)| {
                p.text.get(r).is_some_and(|t| {
                    !t.is_ascii()
                        && legacy_of_font(&doc.styles.resolve_char(p.props.style.as_deref(), c).font)
                            .is_some_and(|(legacy, _)| reading(t, legacy) == Reading::Legacy)
                })
            })
        })
}

/// How one run is converted.
#[derive(Clone)]
struct Plan {
    legacy: Legacy,
    capitals: bool,
    font: String,
}

/// What a run in `font` needs, under the command's choice of encoding.
fn plan_for(font: &str, forced: Option<Legacy>, chosen_font: Option<&str>) -> Option<Plan> {
    let named = legacy_of_font(font);
    let (legacy, capitals) = match (forced, named) {
        (Some(f), Some((l, caps))) if f == l => (l, caps),
        (Some(f), _) => (f, false),
        (None, Some(found)) => found,
        (None, None) => return None,
    };
    let font = chosen_font.map_or_else(|| if named.is_some() { unicode_font_for(font) } else { font }.to_string(), str::to_string);
    Some(Plan { legacy, capitals, font })
}

/// What the command was asked for.
struct Job {
    forced: Option<Legacy>,
    chosen_font: Option<String>,
    /// What the clear runs of the document are, for the runs that could be either (none for a
    /// given encoding, which is believed).
    votes: Votes,
}

/// Counts for the result.
#[derive(Default)]
struct Tally {
    runs: usize,
    paragraphs: usize,
    /// Runs in an old font whose text is already Unicode, left alone.
    skipped: usize,
    fonts: BTreeMap<String, String>,
}

fn convert(s: &mut Session, v: &Value) -> CmdResult {
    let forced = match p::str(v, "from").unwrap_or("auto") {
        "auto" => None,
        "tcvn3" => Some(Legacy::Tcvn3),
        "vni" => Some(Legacy::Vni),
        other => return Err(CmdError::Params(format!("from: {other:?} isn't auto, tcvn3 or vni"))),
    };
    let chosen_font = p::str(v, "font").map(str::trim).filter(|f| !f.is_empty()).map(str::to_string);
    let votes = if forced.is_none() { votes(&s.doc) } else { Votes::default() };
    let job = Job { forced, chosen_font, votes };
    let mut tally = Tally::default();
    match forced {
        // The given encoding: the selection, whatever its font.
        Some(_) => {
            let (a, b) = s.sel.ordered();
            if a == b {
                return Err(CmdError::Disabled(format!("{ID}: select the text to convert, or leave out `from` to convert the legacy fonts")));
            }
            let mut shift = 0isize;
            for path in s.doc.paths_between(&a, &b) {
                let from = if path == a.path { a.off } else { 0 };
                let to = if path == b.path { Some(b.off) } else { None };
                let delta = convert_para(s, a.story, &path, (from, to), &job, &mut tally)?;
                if path == b.path {
                    shift = delta;
                }
            }
            // The selection keeps covering the converted text, whose length may have changed.
            let end = Pos { off: b.off.saturating_add_signed(shift), ..b.clone() };
            if s.sel.anchor == a {
                s.sel.focus = end;
            } else {
                s.sel.anchor = end;
            }
        }
        // Every run in a legacy font, everywhere.
        None => {
            let mut seen = 0usize;
            for story in s.doc.shown_stories() {
                for path in s.doc.para_paths(story) {
                    seen += 1;
                    if seen > MAX_PARAS {
                        return Err(CmdError::Params(format!("the document has more than {MAX_PARAS} paragraphs")));
                    }
                    convert_para(s, story, &path, (0, None), &job, &mut tally)?;
                }
            }
        }
    }
    let styles = if forced.is_none() { convert_styles(s, job.chosen_font.as_deref(), &mut tally) } else { 0 };
    Ok(json!({"runs": tally.runs, "paragraphs": tally.paragraphs, "styles": styles, "skipped": tally.skipped, "fonts": tally.fonts}))
}

/// How the runs in old fonts read, over the whole document (up to [`MAX_PARAS`] paragraphs).
fn votes(doc: &wordcraft_doc::Document) -> Votes {
    let mut votes = Votes::default();
    let paras = doc.shown_stories().into_iter().flat_map(|story| doc.para_paths(story).into_iter().map(move |path| (story, path)));
    for (story, path) in paras.take(MAX_PARAS) {
        let Some(p) = doc.para(story, &path) else { continue };
        for (r, c) in p.run_ranges() {
            let Some((legacy, _)) = legacy_of_font(&doc.styles.resolve_char(p.props.style.as_deref(), c).font) else { continue };
            if let Some(t) = p.text.get(r) {
                votes.add(legacy, reading(t, legacy));
            }
        }
    }
    votes
}

/// Converts the runs of one paragraph in `from..to` (bytes; `None` = its end). Returns how many
/// bytes longer the paragraph got; counts go to `tally`.
fn convert_para(
    s: &mut Session,
    story: StoryRef,
    path: &Path,
    (from, to): (usize, Option<usize>),
    job: &Job,
    tally: &mut Tally,
) -> Result<isize, CmdError> {
    let (forced, chosen_font) = (job.forced, job.chosen_font.as_deref());
    let Some(para) = s.doc.para(story, path) else { return Ok(0) };
    let to = to.unwrap_or(para.len()).min(para.len());
    let pstyle = para.props.style.clone();
    // (start, end, plan) per run piece, in text order.
    let mut pieces: Vec<(usize, usize, Plan)> = Vec::new();
    for (range, props) in para.run_ranges() {
        let (start, end) = (range.start.max(from), range.end.min(to));
        if start >= end || para.text.get(start..end).is_none() {
            continue;
        }
        let font = s.doc.styles.resolve_char(pstyle.as_deref(), props).font;
        let Some(plan) = plan_for(&font, forced, chosen_font) else { continue };
        // Unicode typed over an old font (Unikey after opening the file) is left as it is.
        if para.text.get(start..end).is_some_and(|t| job.votes.keep(plan.legacy, reading(t, plan.legacy))) {
            tally.skipped += 1;
            continue;
        }
        tally.fonts.insert(font, plan.font.clone());
        pieces.push((start, end, plan));
    }
    // The paragraph mark: new text typed at its end uses the Unicode font too.
    let mark_font = s.doc.styles.resolve_char(pstyle.as_deref(), &para.mark).font;
    let mark_plan = if forced.is_none() { plan_for(&mark_font, None, chosen_font) } else { None };
    if pieces.is_empty() && mark_plan.is_none() {
        return Ok(0);
    }
    let para = s.doc.para_mut(story, path)?;
    let mut grown = 0isize;
    // Right to left, so the offsets before each piece hold.
    for (start, end, plan) in pieces.iter().rev() {
        let mut props: CharProps = para.props_of_char(*start).clone();
        set_font(&mut props, &plan.font);
        // Objects in the run (pictures, note references, fields, text boxes) stay: only the text
        // between them is replaced, last stretch first.
        let old = para.text.get(*start..*end).unwrap_or_default().to_string();
        let mut stretches = Vec::new();
        let mut at = *start;
        for text in old.split(OBJ) {
            stretches.push((at, text));
            at += text.len() + OBJ.len_utf8();
        }
        let mut piece_grown = 0isize;
        for (at, text) in stretches.into_iter().rev() {
            let new = to_unicode(text, plan.legacy, plan.capitals);
            if new != text {
                para.delete(at, at + text.len())?;
                para.insert_text(at, &new, &props)?;
                piece_grown += isize::try_from(new.len()).unwrap_or(0) - isize::try_from(text.len()).unwrap_or(0);
            }
        }
        let font = plan.font.clone();
        para.format(*start, end.saturating_add_signed(piece_grown), &move |c| set_font(c, &font))?;
        grown += piece_grown;
        tally.runs += 1;
    }
    if let Some(plan) = mark_plan {
        set_font(&mut para.mark, &plan.font);
    }
    para.touch();
    if !pieces.is_empty() {
        tally.paragraphs += 1;
    }
    Ok(grown)
}

fn set_font(c: &mut CharProps, font: &str) {
    c.font = Some(font.to_string());
    c.font_cs = Some(font.to_string());
}

/// Styles (and the document defaults) in a legacy font get the Unicode one. Returns how many.
fn convert_styles(s: &mut Session, chosen_font: Option<&str>, tally: &mut Tally) -> usize {
    let legacy = |c: &CharProps| c.font.as_deref().and_then(legacy_of_font).is_some();
    if !legacy(&s.doc.styles.default_chr) && !s.doc.styles.styles.iter().any(|st| legacy(&st.chr)) {
        return 0;
    }
    let mut changed = 0;
    let sheet = std::sync::Arc::make_mut(&mut s.doc.styles);
    let mut fix = |c: &mut CharProps| {
        let Some(font) = c.font.clone() else { return };
        if let Some(plan) = plan_for(&font, None, chosen_font) {
            tally.fonts.insert(font, plan.font.clone());
            set_font(c, &plan.font);
            changed += 1;
        }
    };
    fix(&mut sheet.default_chr);
    for style in &mut sheet.styles {
        fix(&mut style.chr);
    }
    changed
}

#[cfg(test)]
mod tests;
