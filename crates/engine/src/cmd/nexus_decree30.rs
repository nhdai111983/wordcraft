//! NexusOffice: lay out an existing document as a Vietnamese administrative document, following
//! the presentation rules of Decree 30/2020/NĐ-CP (Appendix I): A4 paper, margins of 20 mm top
//! and bottom, 30 mm left and 15 mm right, Times New Roman, body text of 13–14 pt, justified body
//! paragraphs with a first-line indent, single to 1.5 line spacing and at least 6 pt between
//! paragraphs. New Vietnamese documents start this way already (`session/query.rs`
//! `regional_defaults`); this command brings a document written elsewhere in line.
//!
//! Headings, the national motto block and signature blocks are recognised by how they look:
//! a centred or right-aligned paragraph, a paragraph whose text is all bold, or one with an
//! outline level keeps its size, alignment and indents. Paragraphs in tables, headers, footers,
//! notes and text boxes only change font. Symbol fonts (Wingdings, Symbol…) stay as they are.
//! The whole change is one undo step.

use serde_json::{Value, json};
use wordcraft_doc::para::{InlineObject, Paragraph};
use wordcraft_doc::props::{Align, CharProps, LineSpacing};
use wordcraft_doc::symbol_fonts::is_symbol_font;
use wordcraft_doc::{Block, PartKind, Path, StoryRef};

use crate::{CmdError, CmdResult, CommandSpec, Session};

/// The command id.
pub const ID: &str = "format.decree30";

/// The font the decree asks for (a Unicode font of TCVN 6909:2001).
pub const FONT: &str = "Times New Roman";
/// Body text size range, points.
const BODY_MIN: f32 = 13.0;
const BODY_MAX: f32 = 14.0;
/// First-line indent of a body paragraph: 1.27 cm.
const FIRST_LINE_CM: f32 = 1.27;
/// The decree allows 1–1.27 cm; an indent already in that range stays.
const FIRST_LINE_MIN_CM: f32 = 1.0;
/// Space after a paragraph, at least, points.
const MIN_SPACE_AFTER: f32 = 6.0;
/// Line spacing, as a multiple of single spacing.
const MIN_LINES: f32 = 1.0;
const MAX_LINES: f32 = 1.5;
/// A line as tall as its text (single spacing) is about this much of the font size.
const SINGLE_LINE: f32 = 1.15;
/// Page margins, millimetres: top, bottom, left, right.
const MARGINS_MM: [f32; 4] = [20.0, 20.0, 30.0, 15.0];
/// The most paragraphs one call changes: hostile documents stay bounded.
const MAX_PARAS: usize = 200_000;

fn mm(v: f32) -> f32 {
    v * wordcraft_geom::PT_PER_CM / 10.0
}

fn cm(v: f32) -> f32 {
    v * wordcraft_geom::PT_PER_CM
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new(ID, "Administrative Document Format", "Home › Paragraph", decree30).params(
            r#"{} → {"sections": n, "paragraphs": n, "bodyParagraphs": n, "pageNumbers": bool}: A4 paper, margins 20/20/30/15 mm, Times New Roman, body text 13 pt (13–14 kept), body paragraphs justified with a 1.27 cm first-line indent, line spacing between single and 1.5, at least 6 pt after, and page numbers centred at the top from page 2 when the document has none. Centred, right-aligned, all-bold and outline-level paragraphs keep their size and layout; tables, headers, footers, notes and text boxes change font only. One undo step."#,
        ),
    ]
}

fn decree30(s: &mut Session, _v: &Value) -> CmdResult {
    let sections = page_setup(s)?;
    let stories = s.doc.shown_stories();
    let (mut paragraphs, mut body) = (0usize, 0usize);
    for story in stories {
        for path in s.doc.para_paths(story) {
            if paragraphs >= MAX_PARAS {
                return Err(CmdError::Params(format!("the document has more than {MAX_PARAS} paragraphs")));
            }
            paragraphs += 1;
            let top_level = story == StoryRef::Body && path.0.len() == 1;
            if format_para(s, story, &path, top_level)? {
                body += 1;
            }
        }
    }
    let page_numbers = page_numbers(s)?;
    Ok(json!({"sections": sections, "paragraphs": paragraphs, "bodyParagraphs": body, "pageNumbers": page_numbers}))
}

/// BR-ND30-08: page numbers centred in the top margin from page 2, 13 pt (the decree's Appendix I
/// rule: no number on the first page). Only for a document that has none yet and whose first
/// section has no header of its own: numbers someone already placed, and headers with content,
/// stay as they are. Returns whether numbers were added.
fn page_numbers(s: &mut Session) -> Result<bool, CmdError> {
    let has_page_field = s.doc.parts.iter().filter(|(_, part)| matches!(part.kind, PartKind::Header | PartKind::Footer)).any(|(id, _)| {
        let story = StoryRef::Part(*id);
        s.doc.para_paths(story).iter().filter_map(|path| s.doc.para(story, path)).any(|p| {
            p.objects.iter().any(|o| {
                matches!(o, InlineObject::Field { instr, .. } | InlineObject::FieldStart { instr, .. }
                    if instr.split_whitespace().next().is_some_and(|n| n.eq_ignore_ascii_case("PAGE")))
            })
        })
    });
    let Some((first_end, headers)) = s.doc.sections().first().map(|(end, x)| (*end, x.headers)) else { return Ok(false) };
    let own_header = [headers.default, headers.first, headers.even]
        .into_iter()
        .flatten()
        .any(|id| s.doc.para_paths(StoryRef::Part(id)).iter().any(|path| s.doc.para(StoryRef::Part(id), path).is_some_and(|p| !p.is_empty())));
    if has_page_field || own_header {
        return Ok(false);
    }
    let props =
        CharProps { font: Some(FONT.into()), font_cs: Some(FONT.into()), size: Some(BODY_MIN), size_cs: Some(BODY_MIN), ..Default::default() };
    let mut para = Paragraph::new().styled("Header");
    para.props.align = Some(Align::Center);
    para.mark = props.clone();
    let field = InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() };
    para.insert_object(0, field, &props)?;
    let id = s.doc.add_part(PartKind::Header, vec![std::sync::Arc::new(Block::Para(para))]);
    let empty = s.doc.add_part(PartKind::Header, vec![std::sync::Arc::new(Block::Para(Paragraph::new().styled("Header")))]);
    let x = s.doc.section_mut(first_end);
    x.headers.default = Some(id);
    x.headers.first = Some(empty);
    x.title_page = true;
    Ok(true)
}

/// Every section on A4 in its own orientation, with the decree's margins.
fn page_setup(s: &mut Session) -> Result<usize, CmdError> {
    let (_, w, h) =
        wordcraft_geom::PAPER_SIZES.iter().find(|(n, _, _)| *n == "A4").copied().ok_or_else(|| CmdError::Failed("no A4 paper size".into()))?;
    let ends: Vec<usize> = s.doc.sections().iter().map(|(e, _)| *e).collect();
    let [t, b, l, r] = MARGINS_MM.map(mm);
    for &end in &ends {
        let x = s.doc.section_mut(end);
        (x.page_w, x.page_h) = if x.landscape { (h, w) } else { (w, h) };
        (x.margin_top, x.margin_bottom, x.margin_left, x.margin_right) = (t, b, l, r);
    }
    Ok(ends.len())
}

/// Formats one paragraph; returns whether it was treated as body text.
fn format_para(s: &mut Session, story: StoryRef, path: &Path, top_level: bool) -> Result<bool, CmdError> {
    let Some(para) = s.doc.para(story, path) else { return Ok(false) };
    let styles = s.doc.styles.clone();
    let pstyle = para.props.style.clone();
    let rp = styles.resolve_para(&para.props);
    let runs: Vec<(std::ops::Range<usize>, CharProps)> = para.run_ranges().map(|(r, c)| (r, c.clone())).collect();
    let resolved: Vec<_> = runs.iter().map(|(_, c)| styles.resolve_char(pstyle.as_deref(), c)).collect();
    let visible = para.text.chars().any(|c| !c.is_whitespace() && c != wordcraft_doc::para::OBJ);
    let all_bold = !resolved.is_empty() && resolved.iter().all(|c| c.bold);
    let heading = matches!(rp.align, Align::Center | Align::Right) || all_bold || rp.outline_level.is_some();
    let body = top_level && visible && !heading;
    let mark = styles.resolve_char(pstyle.as_deref(), &para.mark);

    let p = s.doc.para_mut(story, path)?;
    // BR-ND30-02/03: the font everywhere, the size in body text.
    for ((range, _), rc) in runs.iter().zip(&resolved) {
        let font = !is_symbol_font(&rc.font);
        let size = body && !(BODY_MIN..=BODY_MAX).contains(&rc.size);
        if font || size {
            p.format(range.start, range.end, &|c| set_char(c, font, size))?;
        }
    }
    set_char(&mut p.mark, !is_symbol_font(&mark.font), body && !(BODY_MIN..=BODY_MAX).contains(&mark.size));

    if body {
        // BR-ND30-04: justified, first-line indent; a numbered paragraph keeps its own indents.
        if matches!(rp.align, Align::Left | Align::Justify) {
            p.props.align = Some(Align::Justify);
            let first = rp.indent_first;
            if rp.numbering.is_none()
                && rp.indent_chars[2] == 0.0
                && !(cm(FIRST_LINE_MIN_CM) - 0.5..=cm(FIRST_LINE_CM) + 0.5).contains(&first)
                && first >= 0.0
            {
                p.props.indent_first = Some(cm(FIRST_LINE_CM));
                p.props.cancel_char_indents(false, false, true);
            }
        }
        // BR-ND30-05: line spacing between single and 1.5, at least 6 pt after.
        let size = resolved.iter().map(|c| c.size.clamp(BODY_MIN, BODY_MAX)).fold(BODY_MIN, f32::max);
        let lines = match rp.line_spacing {
            LineSpacing::Multiple(m) if m < MIN_LINES => Some(LineSpacing::Multiple(MIN_LINES)),
            LineSpacing::Multiple(m) if m > MAX_LINES => Some(LineSpacing::Multiple(MAX_LINES)),
            LineSpacing::AtLeast(pt) | LineSpacing::Exactly(pt) if pt < size * SINGLE_LINE * MIN_LINES => Some(LineSpacing::Multiple(MIN_LINES)),
            LineSpacing::AtLeast(pt) | LineSpacing::Exactly(pt) if pt > size * SINGLE_LINE * MAX_LINES => Some(LineSpacing::Multiple(MAX_LINES)),
            _ => None,
        };
        if lines.is_some() {
            p.props.line_spacing = lines;
        }
        if !rp.after_auto && rp.space_after < MIN_SPACE_AFTER {
            p.props.space_after = Some(MIN_SPACE_AFTER);
        }
    }
    p.touch();
    Ok(body)
}

fn set_char(c: &mut CharProps, font: bool, size: bool) {
    if font {
        c.font = Some(FONT.into());
        c.font_cs = Some(FONT.into());
    }
    if size {
        c.size = Some(BODY_MIN);
        c.size_cs = Some(BODY_MIN);
    }
}

#[cfg(test)]
mod tests;
