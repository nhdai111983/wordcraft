//! NexusOffice: Vietnamese letters whose upper mark the font leaves out or flattens.
//!
//! Ậ, Ặ, Ệ and Ộ carry a mark above and the dot below. Some fonts build them so that the upper
//! mark is missing or hardly shows:
//! - Carlito (the open twin of Calibri, and the first face of the sans-serif fallback list) leaves
//!   the circumflex out: "CỘNG HÒA XÃ HỘI" draws as "CỌNG HÒA XÃ HỌI".
//! - Arial (and Courier New) squeeze it into a flat strip resting on the letter, which their
//!   TrueType instructions open up on Windows' own text renderer; drawn without those
//!   instructions, as here, it merges into the top of the letter at text sizes.
//!
//! Such a letter is drawn from the font's own letter with the upper mark (Ậ from Â and the dot
//! below) when the font loads: the plain letter in the glyph's component list becomes that letter,
//! and the flattened mark, if any, an empty glyph. Each change rewrites a glyph id in place (two
//! bytes), so nothing else in the font moves. Fonts whose stacked letters keep at least half the
//! height of their upper mark are left as they are.

use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::prelude::{LocationRef, Size};
use skrifa::raw::types::Tag;
use skrifa::raw::{FontRef, TableProvider};
use skrifa::{GlyphId, MetadataProvider};

/// (letter with both marks, the plain letter, the letter with the upper mark alone).
const STACKED: [(char, char, char); 8] =
    [('Ậ', 'A', 'Â'), ('ậ', 'a', 'â'), ('Ặ', 'A', 'Ă'), ('ặ', 'a', 'ă'), ('Ệ', 'E', 'Ê'), ('ệ', 'e', 'ê'), ('Ộ', 'O', 'Ô'), ('ộ', 'o', 'ô')];

/// A stacked letter whose upper mark rises less than this share of the single-mark letter's is
/// redrawn. Arial's rise 43–49 %, Times New Roman Bold's (which reads well) 54–58 %, Carlito's 0.
const MIN_MARK_SHARE: f32 = 0.5;

/// Component flags (OpenType `glyf`).
const ARG_WORDS: u16 = 0x0001;
const ARGS_ARE_XY: u16 = 0x0002;
const HAS_SCALE: u16 = 0x0008;
const MORE: u16 = 0x0020;
const HAS_XY_SCALE: u16 = 0x0040;
const HAS_2X2: u16 = 0x0080;

/// Lowest and highest point of an outline (font units, y up).
#[derive(Default)]
struct Extent(Option<(f32, f32)>);

impl Extent {
    fn see(&mut self, y: f32) {
        self.0 = Some(self.0.map_or((y, y), |(lo, hi)| (lo.min(y), hi.max(y))));
    }
}

impl OutlinePen for Extent {
    fn move_to(&mut self, _: f32, y: f32) {
        self.see(y);
    }
    fn line_to(&mut self, _: f32, y: f32) {
        self.see(y);
    }
    fn quad_to(&mut self, _: f32, _: f32, _: f32, y: f32) {
        self.see(y);
    }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, y: f32) {
        self.see(y);
    }
    fn close(&mut self) {}
}

/// One component of a composite glyph.
struct Component {
    /// Offset of its glyph id in the glyph's bytes.
    id_at: usize,
    gid: u32,
    /// Vertical offset (font units).
    dy: i32,
}

/// The font's bytes with its stacked letters redrawn, or None when it has none to redraw (or
/// isn't a TrueType-outline font this can read).
pub(super) fn repair(data: &[u8], index: u32) -> Option<Vec<u8>> {
    let f = FontRef::from_index(data, index).ok()?;
    let glyf = f.table_directory().table_records().iter().find(|r| r.tag() == Tag::new(b"glyf"))?;
    let (glyf_at, glyf_len) = (glyf.offset() as usize, glyf.length() as usize);
    let loca = f.loca(None).ok()?;
    // A glyph's bytes and their place in the file.
    let glyph = |gid: u32| -> Option<(usize, &[u8])> {
        let i = gid as usize;
        let (start, end) = (loca.get_raw(i)? as usize, loca.get_raw(i + 1)? as usize);
        if start > end || end > glyf_len {
            return None;
        }
        let at = glyf_at + start;
        Some((at, data.get(at..glyf_at + end)?))
    };
    // (lowest, highest) point of the glyph as drawn; an empty glyph has none.
    let outlines = f.outline_glyphs();
    let extent = |gid: u32| {
        let mut pen = Extent::default();
        outlines.get(GlyphId::new(gid))?.draw(DrawSettings::unhinted(Size::unscaled(), LocationRef::default()), &mut pen).ok()?;
        pen.0
    };
    let charmap = f.charmap();
    let blank = charmap.map(' ').map(|g| g.to_u32()).filter(|&g| glyph(g).is_some_and(|(_, b)| b.is_empty()));
    let mut patches = Vec::new();
    for (stacked, plain, upper) in STACKED {
        let (Some(s), Some(p), Some(u)) = (charmap.map(stacked), charmap.map(plain), charmap.map(upper)) else { continue };
        let (s, p, u) = (s.to_u32(), p.to_u32(), u.to_u32());
        let (Some((_, ts)), Some((_, tp)), Some((_, tu))) = (extent(s), extent(p), extent(u)) else { continue };
        let mark = tu - tp;
        if mark <= 0.0 || ts - tp >= mark * MIN_MARK_SHARE {
            continue;
        }
        let (Some((at, bytes)), Ok(u16_upper)) = (glyph(s), u16::try_from(u)) else { continue };
        let Some(parts) = components(bytes) else { continue };
        if !parts.iter().any(|c| c.gid == p) {
            continue;
        }
        let mut these = Vec::new();
        for c in &parts {
            if c.gid == p {
                these.push((at + c.id_at, u16_upper));
            } else if let Some((low, _)) = extent(c.gid)
                && low + c.dy as f32 >= tp
            {
                // A mark above the plain letter: the single-mark letter brings its own.
                let Some(Ok(b)) = blank.map(u16::try_from) else {
                    these.clear();
                    break;
                };
                these.push((at + c.id_at, b));
            }
        }
        patches.extend(these);
    }
    if patches.is_empty() {
        return None;
    }
    let mut out = data.to_vec();
    for (at, gid) in patches {
        out.get_mut(at..at + 2)?.copy_from_slice(&gid.to_be_bytes());
    }
    Some(out)
}

/// The components of composite glyph `glyph`, or None when it is a simple glyph or a component
/// is placed by matching points (its offset unknown here).
fn components(glyph: &[u8]) -> Option<Vec<Component>> {
    let u = |at: usize| glyph.get(at..at + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    // A composite glyph has a negative contour count, then its bounding box.
    if (u(0)? as i16) >= 0 {
        return None;
    }
    let mut out = Vec::new();
    let mut at = 10;
    loop {
        let flags = u(at)?;
        if flags & ARGS_ARE_XY == 0 {
            return None;
        }
        let gid = u32::from(u(at + 2)?);
        let dy = if flags & ARG_WORDS != 0 { i32::from(u(at + 6)? as i16) } else { i32::from(*glyph.get(at + 5)? as i8) };
        out.push(Component { id_at: at + 2, gid, dy });
        at += 4 + if flags & ARG_WORDS != 0 { 4 } else { 2 };
        at += if flags & HAS_SCALE != 0 {
            2
        } else if flags & HAS_XY_SCALE != 0 {
            4
        } else if flags & HAS_2X2 != 0 {
            8
        } else {
            0
        };
        if flags & MORE == 0 {
            return Some(out);
        }
    }
}
