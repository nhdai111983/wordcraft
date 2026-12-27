//! NexusOffice: Review › Display for Review, all four views.
//!
//! - All Markup: every tracked change marked up.
//! - Simple Markup: the final text, with a bar in the margin beside each changed line.
//! - No Markup: the final text alone.
//! - Original: the text as it was before the tracked changes, formatting included.
//!
//! Original is drawn from a copy of the document ([`original_of`]) in which insertions are left out
//! as deletions are from the final text, and deletions are ordinary text. The copy holds the same
//! characters in the same places, so the caret and selection still name the document's own.

use std::borrow::Cow;
use std::sync::Arc;

use serde_json::{Value, json};
use wordcraft_doc::{Block, Blocks, CharProps, Document, Paragraph};
use wordcraft_layout::DocLayout;
use wordcraft_layout::display::DisplayOptions;

use super::fmt_revisions as fmt;
use crate::{CmdError, CmdResult, Session, p};

/// How deep tables nest before the walk stops.
const MAX_DEPTH: usize = 64;

/// What is shown while markup is off ([`crate::view::ViewState::show_markup`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CleanView {
    /// No Markup.
    #[default]
    Final,
    Simple,
    Original,
}

/// The view's part of Display for Review. Not saved: a new session shows the final text or all markup.
#[derive(Clone, Debug, Default)]
pub struct ReviewView {
    pub clean: CleanView,
    /// The original text, with the document and revision it was made from.
    copy: Option<(u64, u64, Arc<Document>)>,
}

/// `review.markup`.
pub(crate) fn set(s: &mut Session, v: &Value) -> CmdResult {
    let (markup, clean) = match p::str(v, "value") {
        None => (!s.view.show_markup, CleanView::Final),
        Some("all") => (true, CleanView::Final),
        Some("simple") => (false, CleanView::Simple),
        Some("noMarkup") => (false, CleanView::Final),
        Some("original") => (false, CleanView::Original),
        Some(_) => return Err(CmdError::Params("`value` is all, simple, noMarkup or original".into())),
    };
    s.view.show_markup = markup;
    s.view.review = ReviewView { clean, copy: None };
    // Without markup, deletions (or insertions) leave the layout.
    s.relayout();
    Ok(json!({"showMarkup": markup, "value": s.review_view()}))
}

impl Session {
    /// The view Display for Review shows: `all`, `simple`, `noMarkup` or `original`.
    pub fn review_view(&self) -> &'static str {
        match self.view.review.clean {
            _ if self.view.show_markup => "all",
            CleanView::Final => "noMarkup",
            CleanView::Simple => "simple",
            CleanView::Original => "original",
        }
    }

    pub fn shows_original(&self) -> bool {
        !self.view.show_markup && self.view.review.clean == CleanView::Original
    }

    /// Simple Markup: the final text with change bars.
    pub fn shows_simple_markup(&self) -> bool {
        !self.view.show_markup && self.view.review.clean == CleanView::Simple
    }

    /// The document the pages are laid out and drawn from: a copy of the original text in the
    /// Original view, once [`Session::layout`] has laid it out; else the document.
    pub fn page_document(&self) -> &Document {
        match &self.view.review.copy {
            Some((id, rev, copy)) if self.shows_original() && (*id, *rev) == (self.document_id(), self.rev()) => copy,
            _ => &self.doc,
        }
    }

    /// The copy [`Session::page_document`] gives, made again after a change; `None` outside the
    /// Original view.
    pub(crate) fn original_copy(&mut self) -> Option<Arc<Document>> {
        if !self.shows_original() {
            self.view.review.copy = None;
            return None;
        }
        let at = (self.document_id(), self.rev());
        if let Some((id, rev, copy)) = &self.view.review.copy
            && (*id, *rev) == at
        {
            return Some(copy.clone());
        }
        let copy = Arc::new(original_of(&self.doc));
        self.view.review.copy = Some((at.0, at.1, copy.clone()));
        Some(copy)
    }

    /// Text typed or deleted with Track Changes on doesn't show in the original text: the view goes
    /// to All Markup, so the user sees what the edit did.
    pub(crate) fn show_tracked_edit(&mut self, before: Option<&Document>) {
        let edited = |d: &Document| d.body != self.doc.body || d.parts != self.doc.parts;
        if self.shows_original() && self.doc.settings.track_changes && before.is_some_and(edited) {
            self.view.show_markup = true;
            self.view.review = ReviewView::default();
            self.relayout();
        }
    }
}

/// The document as pages: what is laid out, the pages, and how they are drawn. The three go together:
/// drawn any other way, a deleted word leaves a gap or shows as text.
pub struct Output<'a> {
    pub doc: Cow<'a, Document>,
    pub layout: Arc<DocLayout>,
    pub display: DisplayOptions,
}

impl Session {
    /// The pages as they print: with tracked changes marked up (Print Markup), else the final text,
    /// or the original text while that is the view.
    pub fn output(&self, markup: bool) -> Output<'_> {
        self.pages_with(markup, markup, false)
    }

    /// The pages as pictures of what the window shows: marked up when it shows markup, or with
    /// `markup` whatever it shows.
    pub fn picture_output(&self, markup: bool) -> Output<'_> {
        self.pages_with(markup || self.view.show_markup, markup, self.shows_simple_markup())
    }

    /// A page of [`Session::output`]`(markup)`'s layout, drawn as it prints (the print preview).
    pub fn render_output_page(&self, page: &wordcraft_layout::Page, scale: f32, markup: bool) -> wordcraft_render::Rendered {
        let display = DisplayOptions { markup, ..crate::strict::png_display() };
        wordcraft_render::render_page(&self.output_document(markup), page, scale, &wordcraft_render::RenderOptions { display, ..Default::default() })
    }

    fn pages_with(&self, marks: bool, balloons: bool, change_bars: bool) -> Output<'_> {
        let doc = self.output_document(marks);
        let layout = self.export_layout_of(&doc, marks, balloons);
        let display = DisplayOptions { markup: marks, change_bars: change_bars && !marks, ..crate::strict::png_display() };
        Output { doc, layout, display }
    }

    /// The text that goes out: the original text while it is the view (and no markup is asked for),
    /// else the document; its fields show the results Word fills in for output.
    pub(crate) fn output_document(&self, markup: bool) -> Cow<'_, Document> {
        let doc = self.exported_document(markup);
        match crate::cmd::references::output_fields(&doc) {
            Some(fresh) => Cow::Owned(fresh),
            None => doc,
        }
    }

    /// [`Session::output_document`] with its fields as stored, for an export that refreshes them itself.
    pub(crate) fn exported_document(&self, markup: bool) -> Cow<'_, Document> {
        if !markup && self.shows_original() { Cow::Owned(original_of(&self.doc)) } else { Cow::Borrowed(&self.doc) }
    }
}

/// `doc` as it was before its tracked changes, laid out and drawn as the final text is (deletions
/// left out): insertions count as deleted, deletions as ordinary text, and formatting is what it was.
/// No character is removed, so positions stay. A paragraph mark that was inserted still ends its
/// paragraph.
pub fn original_of(doc: &Document) -> Document {
    let mut d = doc.clone();
    blocks(&mut d.body, 0);
    fmt::resolve_containers(&mut d.body, false, 0);
    for part in d.parts.values_mut() {
        blocks(&mut part.blocks, 0);
        fmt::resolve_containers(&mut part.blocks, false, 0);
    }
    fmt::resolve_section(&mut d.last_section, false);
    if d.styles.styles.iter().any(|st| st.para_change.is_some() || st.chr_change.is_some()) {
        for st in &mut Arc::make_mut(&mut d.styles).styles {
            fmt::resolve_style(st, false);
        }
    }
    d
}

fn tracked(c: &CharProps) -> bool {
    c.ins.is_some() || c.del.is_some() || c.fmt_change.is_some()
}

fn changed(p: &Paragraph) -> bool {
    tracked(&p.mark) || p.props.fmt_change.is_some() || p.props.num_change.is_some() || p.runs.iter().any(|r| tracked(&r.props))
}

fn blocks(bl: &mut Blocks, depth: usize) {
    if depth > MAX_DEPTH {
        return;
    }
    for b in bl.iter_mut() {
        match &**b {
            Block::Para(p) if !changed(p) => continue,
            _ => {}
        }
        match Arc::make_mut(b) {
            Block::Para(p) => {
                for r in &mut p.runs {
                    before(&mut r.props);
                }
                before(&mut p.mark);
                fmt::resolve_para(&mut p.props, false);
                p.touch();
            }
            Block::Table(t) => {
                for c in t.rows.iter_mut().flat_map(|r| &mut r.cells) {
                    blocks(&mut c.blocks, depth + 1);
                }
            }
        }
    }
}

/// A run before the changes: text inserted since (deleted again or not) is out, the rest is in.
fn before(c: &mut CharProps) {
    fmt::resolve_char(c, false);
    c.del = c.ins.take();
}

#[cfg(test)]
mod tests;
