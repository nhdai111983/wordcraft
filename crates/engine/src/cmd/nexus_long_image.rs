//! NexusOffice (W1.7): the whole document as one tall picture, page under page, to send in a chat
//! app or post where a PDF doesn't open. Each page is drawn as File › Export › Page as PNG draws it.

use serde_json::{Value, json};

use crate::{CmdError, CmdResult, CommandSpec, Session, p};

pub const ID: &str = "file.exportLongImage";

/// The space between two pages, in pixels at scale 1, and its colour (a light grey, so the page
/// edges show on a white page).
const GAP: f32 = 16.0;
const GAP_RGBA: [u8; 4] = [0xE6, 0xE6, 0xE6, 0xFF];
/// A JPEG writes each side in 16 bits, so a taller picture can't be encoded.
const JPEG_MAX_SIDE: f32 = u16::MAX as f32;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new(ID, "Export as One Long Picture", "File › Export", export)
            .params(r#"{"path": string (.png or .jpg), "scale"?: px per pt (default 1.5; lowered to keep the picture within the raster budget)} → {"path", "pages", "width", "height", "scale"}: every page, top to bottom, as one picture"#)
            .pure(),
    ]
}

fn export(s: &mut Session, v: &Value) -> CmdResult {
    let path = p::str(v, "path").ok_or_else(|| CmdError::Params(format!("{ID}: missing `path`")))?;
    let lower = path.to_ascii_lowercase();
    let jpeg = lower.ends_with(".jpg") || lower.ends_with(".jpeg");
    if !jpeg && !lower.ends_with(".png") {
        return Err(CmdError::Params(format!("{ID}: the path must end in .png or .jpg")));
    }
    let wanted = p::f32(v, "scale").unwrap_or(1.5).clamp(0.1, 4.0);
    let out = s.picture_output(false);
    let layout = &out.layout;
    let pages = &layout.pages;
    if pages.is_empty() {
        return Err(CmdError::Failed("the document has no pages".into()));
    }
    // Every page and gap at scale 1; the picture keeps within the page raster budget.
    let width1 = pages.iter().map(|pg| pg.w).fold(0.0_f32, f32::max);
    let height1 = pages.iter().map(|pg| pg.h.min(1e6)).sum::<f32>() + GAP * (pages.len() - 1) as f32;
    let budget = wordcraft_geom::MAX_RASTER_PIXELS as f32 * 0.95;
    let fit = (budget / (width1 * height1).max(1.0)).sqrt();
    let mut scale = wanted.min(fit);
    if jpeg {
        // Each page and gap may round up by a pixel.
        let side = JPEG_MAX_SIDE - 2.0 * pages.len() as f32;
        scale = scale.min(side / height1).min(JPEG_MAX_SIDE / width1.max(1.0));
    }
    if !(scale.is_finite() && scale >= 0.05) {
        return Err(CmdError::Failed("the document is too long for one picture; export a PDF instead".into()));
    }
    let opts = wordcraft_render::RenderOptions { display: out.display.clone(), ..Default::default() };
    let rendered: Vec<wordcraft_render::Rendered> = pages.iter().map(|pg| wordcraft_render::render_page(&out.doc, pg, scale, &opts)).collect();
    let width = rendered.iter().map(|r| r.width).max().unwrap_or(1);
    let gap = (GAP * scale).round() as u32;
    let height = rendered.iter().map(|r| r.height).sum::<u32>() + gap * (rendered.len() as u32 - 1);
    let bytes = wordcraft_geom::rgba_bytes(width, height).ok_or_else(|| CmdError::Failed("the picture is too large".into()))? as usize;
    let mut pixels: Vec<u8> = GAP_RGBA.iter().copied().cycle().take(bytes).collect();
    let mut top = 0u32;
    for r in &rendered {
        // Centred, as a page narrower than the widest (a landscape page among portrait ones).
        let left = (width - r.width) / 2;
        let row = r.width as usize * 4;
        for y in 0..r.height {
            let from = y as usize * row;
            let to = ((top + y) as usize * width as usize + left as usize) * 4;
            if let (Some(src), Some(dst)) = (r.pixels.get(from..from + row), pixels.get_mut(to..to + row)) {
                dst.copy_from_slice(src);
            }
        }
        top += r.height + gap;
    }
    let picture = wordcraft_render::Rendered { width, height, pixels };
    let encoded = if jpeg { picture.to_jpeg(90) } else { picture.to_png() };
    if encoded.is_empty() {
        return Err(CmdError::Failed("the picture could not be encoded".into()));
    }
    crate::io::write_file(path, &encoded).map_err(CmdError::Failed)?;
    Ok(json!({"path": path, "pages": rendered.len(), "width": width, "height": height, "scale": scale}))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two pages make one picture taller than either page, as wide as a page; a bad path is refused.
    #[test]
    fn pages_stack_into_one_picture() {
        let mut s = Session::new(wordcraft_doc::Document::default());
        s.run("file.new", &json!({})).unwrap();
        s.run("text.insert", &json!({"text": "Trang một"})).unwrap();
        s.run("insert.pageBreak", &json!({})).unwrap();
        s.run("text.insert", &json!({"text": "Trang hai"})).unwrap();
        let dir = std::env::temp_dir().join(format!("wc-long-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let one = dir.join("one.png");
        let page = s.run("file.exportPng", &json!({"path": one.to_string_lossy(), "scale": 1.0})).unwrap();
        let long = dir.join("long.png");
        let r = s.run(ID, &json!({"path": long.to_string_lossy(), "scale": 1.0})).unwrap();
        assert_eq!(r["pages"], json!(2), "{r}");
        assert!(r["height"].as_u64().unwrap() > 2 * page["height"].as_u64().unwrap(), "two pages and a gap: {r} vs {page}");
        assert_eq!(r["width"], page["width"], "as wide as a page");
        assert!(std::fs::read(&long).unwrap().starts_with(b"\x89PNG"));
        assert!(s.run(ID, &json!({"path": dir.join("x.gif").to_string_lossy()})).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// A long document still makes a JPEG: the picture keeps within JPEG's 65,535-pixel side,
    /// which a PNG of the same pages would pass.
    #[test]
    fn a_long_document_fits_a_jpeg() {
        let mut s = Session::new(wordcraft_doc::Document::default());
        s.run("file.new", &json!({})).unwrap();
        s.run("layout.margins", &json!({"top": 18.0, "bottom": 18.0, "left": 18.0, "right": 18.0})).unwrap();
        s.run("layout.size", &json!({"width": 144.0, "height": 1584.0})).unwrap();
        for i in 0..12 {
            s.run("text.insert", &json!({"text": format!("Trang {i}")})).unwrap();
            s.run("insert.pageBreak", &json!({})).unwrap();
        }
        let dir = std::env::temp_dir().join(format!("wc-long-jpg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("long.jpg");
        let r = s.run(ID, &json!({"path": out.to_string_lossy(), "scale": 4.0}));
        let _ = std::fs::remove_dir_all(&dir);
        let r = r.unwrap();
        assert!(r["pages"].as_u64().unwrap() > 10, "{r}");
        assert!(r["height"].as_u64().unwrap() <= u64::from(u16::MAX), "{r}");
    }
}
