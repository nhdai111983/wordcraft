use super::{DocLayout, Hash, Hasher, Page, Placed, Pos, Rect, WordApp, json};

/// Fingerprint of everything outside the layout that changes how pages render: the view's
/// marks and markup, dark mode, the page colour and watermark, header/body dimming, the media,
/// and (while a drag lasts) the object left out of the page.
/// Taken once per pass.
// lean: a hash of the view inputs stands in for the page-raster revision; the upgrade is an engine render-inputs
// revision that the pages' pictures key on directly.
pub(super) fn view_key(app: &WordApp, dim_body: bool, hidden: Option<&Pos>) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let v = &app.session.view;
    (v.marks, app.session.prefs.marks, v.show_markup, v.dark_mode, wordcraft_render::DARK_PAPER, v.hide_ink, v.draw.replay).hash(&mut h);
    (v.read_mode, v.read_page_color, app.session.prefs.paper_color).hash(&mut h);
    app.session.prefs.markup.hash(&mut h);
    dim_body.hash(&mut h);
    format!("{:?}{:?}{:?}", app.session.doc.settings.page_color, app.session.doc.settings.page_picture, app.session.doc.settings.watermark)
        .hash(&mut h);
    app.session.doc.media.len().hash(&mut h);
    // A page drawn without a dragged object must not pass for the page with it: the drag starts
    // and ends change the key once each, so the page is rendered again then and only then.
    hidden.hash(&mut h);
    h.finish()
}

/// NexusOffice: one laid-out item of a page, fingerprinted as [`page_content_key`] does, with the
/// band of the page (points, top to bottom) it draws in.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct ItemPrint {
    pub(super) key: u64,
    pub(super) y0: f32,
    pub(super) y1: f32,
}

/// What a page texture shows: its key, the drawing it was made with (view, raster scale, page
/// size) and its items.
pub(super) struct PagePrints {
    pub(super) tex_key: u64,
    pub(super) frame: u64,
    pub(super) items: Vec<ItemPrint>,
}

/// The band an item draws in, or `None` when it may draw outside one of its own: turned or
/// rotated content, shape effects (shadows, glow), and anything unknown.
fn item_band(it: &Placed) -> Option<(f32, f32)> {
    let rect = |r: &wordcraft_geom::Rect| Some((r.y, r.y + r.h));
    let level = |s: &wordcraft_geom::Spin| s.deg.abs() < 1e-3;
    match it {
        Placed::Lines { para, l0, l1, y, turn, .. } => {
            if *turn != wordcraft_doc::props::TextDirection::Horizontal || l1 <= l0 {
                return None;
            }
            let first = para.lines.get(*l0)?;
            let last = para.lines.get(l1.checked_sub(1)?)?;
            let h = last.top + last.height - first.top;
            h.is_finite().then_some((*y, *y + h.max(0.0)))
        }
        Placed::Fill { rect: r, .. } => rect(r),
        Placed::Rule { y0, y1, border, .. } => {
            let w = border.width.max(0.0) + 1.0;
            Some((y0.min(*y1) - w, y0.max(*y1) + w))
        }
        Placed::Image { rect: r, spin, .. } | Placed::Graphic { rect: r, spin, .. } if level(spin) => rect(r),
        Placed::Shape { rect: r, spin, effects, .. } if level(spin) && *effects == Default::default() => rect(r),
        Placed::Clip { rect: r, spin, .. } if level(spin) => rect(r),
        // Hit-testing areas: nothing is drawn for them.
        Placed::Cell { .. } | Placed::Object { .. } => Some((0.0, 0.0)),
        _ => None,
    }
}

/// The page's items as prints (body, header and footer, each fingerprinted with its list), or
/// `None` when one of them has no band of its own ([`item_band`]): such a page is drawn whole.
pub(super) fn page_prints(page: &Page) -> Option<Vec<ItemPrint>> {
    let mut out = Vec::new();
    for (n, list) in [&page.items, &page.header, &page.footer].into_iter().enumerate() {
        for it in list.iter() {
            let (y0, y1) = item_band(it)?;
            let mut h = std::collections::hash_map::DefaultHasher::new();
            n.hash(&mut h);
            item_hash(it, &mut h);
            out.push(ItemPrint { key: h.finish(), y0, y1 });
        }
    }
    Some(out)
}

/// The band of the page (points) an edit changed: where the items that are in only one of the
/// two drawings lie. `None` when nothing item-wise changed (something else did: draw it whole).
pub(super) fn changed_band(before: &[ItemPrint], after: &[ItemPrint]) -> Option<(f32, f32)> {
    let mut count: std::collections::HashMap<(u64, u32, u32), i64> = std::collections::HashMap::new();
    let id = |p: &ItemPrint| (p.key, p.y0.to_bits(), p.y1.to_bits());
    for p in before {
        *count.entry(id(p)).or_default() += 1;
    }
    for p in after {
        *count.entry(id(p)).or_default() -= 1;
    }
    let mut band: Option<(f32, f32)> = None;
    for p in before.iter().chain(after) {
        if count.get(&id(p)).is_some_and(|c| *c != 0) && p.y1 > p.y0 {
            band = Some(band.map_or((p.y0, p.y1), |(a, b)| (a.min(p.y0), b.max(p.y1))));
        }
    }
    band
}

/// Points around a changed band drawn again too: ink reaching past its line (stacked
/// Vietnamese marks, italic swashes, underlines) is redrawn with it.
const BAND_MARGIN_PT: f32 = 16.0;

/// The raster rows (first, count) of band `(y0, y1)` (points) with [`BAND_MARGIN_PT`] around
/// it, within a raster `height` rows tall at `scale` pixels a point.
pub(super) fn band_rows((y0, y1): (f32, f32), scale: f32, height: usize) -> Option<(u32, u32)> {
    if !(y0.is_finite() && y1.is_finite() && scale.is_finite()) {
        return None;
    }
    let top = ((y0 - BAND_MARGIN_PT) * scale).floor().max(0.0);
    let bottom = ((y1 + BAND_MARGIN_PT) * scale).ceil().min(height as f32);
    (top.is_finite() && bottom.is_finite() && bottom > top).then_some((top as u32, (bottom - top) as u32))
}

/// Fingerprint of a page's laid-out content. A layout never changes once made, so this is
/// taken once per page and layout ([`PageKeys`]), not every frame.
pub(super) fn page_content_key(page: &Page) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (page.w.to_bits(), page.h.to_bits()).hash(&mut h);
    for list in [&page.items, &page.header, &page.footer] {
        list.len().hash(&mut h);
        for it in list.iter() {
            item_hash(it, &mut h);
        }
    }
    h.finish()
}

/// One item's part of [`page_content_key`] (and its [`ItemPrint`]).
fn item_hash(it: &Placed, h: &mut std::collections::hash_map::DefaultHasher) {
    match it {
        Placed::Lines { para, l0, l1, x, y, turn, .. } => {
            (std::sync::Arc::as_ptr(para) as usize, l0, l1, x.to_bits(), y.to_bits(), turn).hash(h);
        }
        Placed::Fill { rect, color } => format!("{rect:?}{color:?}").hash(h),
        Placed::Rule { x0, y0, x1, y1, border } => format!("{x0}{y0}{x1}{y1}{border:?}").hash(h),
        Placed::Image { rect, media, crop, spin, fx, .. } => format!("{rect:?}{media}{crop:?}{spin:?}{fx:?}").hash(h),
        Placed::Shape { rect, kind, fill, stroke, stroke_width, effects, freeform, spin, extra, .. } => {
            format!("{rect:?}{kind:?}{fill:?}{stroke:?}{stroke_width}{effects:?}{spin:?}{extra:?}").hash(h);
            freeform.as_ref().map(|f| std::sync::Arc::as_ptr(f) as usize).hash(h);
        }
        Placed::Graphic { rect, graphic, spin, .. } => {
            (std::sync::Arc::as_ptr(graphic) as usize, rect.x.to_bits(), rect.y.to_bits(), rect.w.to_bits(), rect.h.to_bits()).hash(h);
            format!("{spin:?}").hash(h)
        }
        Placed::Clip { rect, spin, items } => format!("{rect:?}{spin:?}{items:?}").hash(h),
        Placed::Cell { .. } | Placed::Object { .. } => {}
    }
}

/// The content fingerprints of one layout's pages, taken when a page is first needed (#811).
/// Hashing every item of every page each frame cost tens of milliseconds a frame in a long
/// table (thousands of cell borders per page), idle or scrolling.
#[derive(Default)]
pub(crate) struct PageKeys {
    /// The layout these are for; held so its address can't be reused by another one.
    pub(super) layout: Option<std::sync::Arc<DocLayout>>,
    keys: Vec<Option<u64>>,
    /// Pages fingerprinted since the layout last changed.
    pub(crate) hashed: usize,
}

impl PageKeys {
    pub(super) fn content(&mut self, layout: &std::sync::Arc<DocLayout>, i: usize) -> u64 {
        if !self.layout.as_ref().is_some_and(|l| std::sync::Arc::ptr_eq(l, layout)) {
            self.layout = Some(layout.clone());
            self.keys = vec![None; layout.pages.len()];
            self.hashed = 0;
        }
        if let Some(Some(k)) = self.keys.get(i) {
            return *k;
        }
        let k = layout.pages.get(i).map_or(0, page_content_key);
        if let Some(slot) = self.keys.get_mut(i) {
            *slot = Some(k);
            self.hashed += 1;
        }
        k
    }
}

/// What page `i` shows, whatever its size: its content and the view (`view_key`). The page's picture is versioned
/// by it.
pub(super) fn page_shows(keys: &mut PageKeys, layout: &std::sync::Arc<DocLayout>, i: usize, view: u64) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (view, keys.content(layout, i)).hash(&mut h);
    h.finish()
}

pub(crate) fn page_screen_scale(rect: Rect, page: &Page, fallback: f32) -> f32 {
    if page.w > 0.0 { rect.width() / page.w } else { fallback }
}

/// The layout the page shows: the document's own, or with the table Insert › Table's grid is
/// hovering over (#3931). The preview is laid out on a copy, so the document and its undo history
/// change only when a square is clicked.
pub(super) fn shown_layout(app: &mut WordApp) -> std::sync::Arc<DocLayout> {
    let table = app.canvas.table_preview.take().map(|(rows, cols)| ("insert.table".to_string(), json!({"rows": rows, "cols": cols})));
    let command = app.canvas.command_preview.take();
    app.canvas.command_previewed = command.clone().filter(|_| table.is_none());
    let Some((id, params)) = table.or(command) else {
        app.canvas.table_preview_layout = None;
        return app.session.layout();
    };
    // The caret can move, or the view change, with the grid still hovered: the table then goes
    // somewhere else, or the page is laid out to another width.
    let key = ((id.clone(), params.clone(), app.session.document_id(), app.session.rev(), app.session.sel.clone()), app.session.layout());
    if let Some((k, _, _, l)) = &app.canvas.table_preview_layout
        && k.0 == key.0
        && std::sync::Arc::ptr_eq(&k.1, &key.1)
    {
        return l.clone();
    }
    match app.session.preview_layout(&id, &params) {
        Some((doc, sel, l)) => {
            app.canvas.table_preview_layout = Some((key, doc, sel, l.clone()));
            l
        }
        None => {
            app.canvas.table_preview_layout = None;
            app.session.layout()
        }
    }
}

/// The document the pages of [`shown_layout`] are drawn from: the previewed copy while the page
/// shows Insert › Table's preview, whose paragraph paths are the layout's (#3931).
pub(crate) fn page_doc(app: &WordApp) -> &wordcraft_doc::Document {
    app.canvas.table_preview_layout.as_ref().map_or(&app.session.doc, |(_, doc, _, _)| doc)
}

/// The previewed copy's selection while the page shows Insert › Table's preview: the caret and
/// selection are drawn from it, as the document's own name other places in the preview's layout.
pub(crate) fn preview_sel(app: &WordApp) -> Option<&wordcraft_engine::Selection> {
    app.canvas.table_preview_layout.as_ref().map(|(_, _, sel, _)| sel)
}

/// Whether the pages are drawn dark: View › Switch Modes, or in Read Mode the Page color's
/// Inverse (Switch Modes is ignored there). Drawing over the pages (ink, drag previews) follows it.
pub(crate) fn dark_page(app: &WordApp) -> bool {
    use wordcraft_engine::cmd::view::ReadPageColor;
    let v = &app.session.view;
    if v.read_mode { v.read_page_color == ReadPageColor::Inverse } else { v.dark_mode }
}

/// Render options for this view's page rasters: marks, markup, dark page, header/body dimming.
pub(super) fn page_render_options(app: &WordApp, dim_body: bool) -> wordcraft_render::RenderOptions {
    let mut opts = screen_render_options();
    opts.display.marks = app.session.view.marks;
    opts.display.always = app.session.prefs.marks;
    opts.display.placeholders = true;
    opts.display.markup = app.session.view.show_markup;
    // Ink Replay draws the ink itself, stroke by stroke, over pages without it.
    opts.display.hide_ink = app.session.view.hide_ink || app.session.view.draw.replay;
    opts.display.revisions = app.session.prefs.markup.clone();
    opts.dark = dark_page(app);
    opts.dark_paper = wordcraft_render::DARK_PAPER;
    // A screen tint (View › Paper color) paints the page, unless the page is drawn dark.
    if !opts.dark {
        opts.paper = app.session.prefs.paper_color.color();
    }
    // In Read Mode the Page color sets the paper: Sepia and Inverse as before, None the
    // selected screen tint (white without one).
    if app.session.view.read_mode {
        use wordcraft_engine::cmd::view::ReadPageColor;
        opts.read_paper = Some(match app.session.view.read_page_color {
            ReadPageColor::None => app.session.prefs.paper_color.color(),
            ReadPageColor::Sepia => wordcraft_render::SEPIA_PAPER,
            ReadPageColor::Inverse => wordcraft_doc::props::Rgb::WHITE,
        });
    }
    opts.display.dim_header = !dim_body;
    opts.display.dim_body = dim_body;
    opts
}

/// Render options for page rasters shown on screen, so a page looks as text does in the
/// platform's other apps (exports never change): on macOS, text is darkened the way the system
/// draws it; on Linux and the BSDs it is hinted lightly, as FreeType's `hintslight` draws it
/// there (not darkened: hinted text already has FreeType's weight, and darkening made it
/// look semi-bold).
pub(crate) fn screen_render_options() -> wordcraft_render::RenderOptions {
    wordcraft_render::RenderOptions {
        text_darkening: cfg!(target_os = "macos"),
        hinting: cfg!(all(unix, not(target_os = "macos"))),
        ..Default::default()
    }
}
