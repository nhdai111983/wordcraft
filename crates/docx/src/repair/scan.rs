//! The entries of a ZIP archive found by their local headers, for an archive whose directory (at
//! its end) is lost or whose entries are damaged. Every byte is looked at once and everything
//! inflated is charged to one budget, so a crafted file costs no more than a sound one.

use craft_docx::DocxError;
use miniz_oxide::inflate::{TINFLStatus, decompress_to_vec_with_limit};

/// Most entries looked at, and the most one entry and all of them may expand to: what the reader
/// itself allows a package.
pub(super) const MAX_ENTRIES: usize = 20_000;
pub(super) const MAX_PART: usize = 256 << 20;
pub(super) const MAX_TOTAL: usize = 512 << 20;

const LOCAL: &[u8] = b"PK\x03\x04";
const DESCRIPTOR: &[u8] = b"PK\x07\x08";
const HEADER: usize = 30;

/// An entry as found. `data` is `None` when nothing of it could be read.
pub(super) struct Entry {
    pub name: String,
    pub data: Option<Vec<u8>>,
    /// The whole entry was there and its checksum is right.
    pub intact: bool,
}

fn u16_at(b: &[u8], at: usize) -> Option<usize> {
    b.get(at..at.checked_add(2)?).and_then(|x| <[u8; 2]>::try_from(x).ok()).map(|x| usize::from(u16::from_le_bytes(x)))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at.checked_add(4)?).and_then(|x| <[u8; 4]>::try_from(x).ok()).map(u32::from_le_bytes)
}

/// Is there an entry, a data descriptor, a directory record or the end of the file at `at`?
fn at_boundary(b: &[u8], at: usize) -> bool {
    at == b.len() || b.get(at..at.saturating_add(4)).is_some_and(|s| [LOCAL, DESCRIPTOR, b"PK\x01\x02", b"PK\x05\x06", b"PK\x06\x06"].contains(&s))
}

/// The first record signature at or after `from`, or the end of the file.
fn next_boundary(b: &[u8], from: usize) -> usize {
    let rest = b.get(from..).unwrap_or_default();
    let found = rest.windows(4).position(|w| w.starts_with(b"PK") && at_boundary(w, 0));
    found.map_or(b.len(), |i| from.saturating_add(i))
}

const CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut bit = 0;
        while bit < 8 {
            c = if c & 1 == 1 { (c >> 1) ^ 0xedb8_8320 } else { c >> 1 };
            bit += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(u32::MAX, |c, b| {
        let [low, ..] = (c ^ u32::from(*b)).to_le_bytes();
        (c >> 8) ^ CRC_TABLE.get(usize::from(low)).copied().unwrap_or_default()
    })
}

/// Inflates `raw`: the bytes, and whether the stream was whole. `None` when it would expand past
/// `room`.
fn inflate(raw: &[u8], room: usize) -> Option<(Vec<u8>, bool)> {
    match decompress_to_vec_with_limit(raw, room) {
        Ok(data) => Some((data, true)),
        Err(e) if e.status == TINFLStatus::HasMoreOutput => None,
        Err(e) => {
            // What came before the damage, without the zeros of the buffer it was read into.
            let mut data = e.output;
            let end = data.iter().rposition(|b| *b != 0).map_or(0, |i| i.saturating_add(1));
            data.truncate(end);
            Some((data, false))
        }
    }
}

/// Every entry of the archive `b`, in order; an error when it goes over the limits.
pub(super) fn entries(b: &[u8]) -> Result<Vec<Entry>, DocxError> {
    let over = |what: &str| DocxError::Limit(format!("repair: {what}"));
    let mut out = Vec::new();
    let mut total = 0usize;
    let mut at = 0usize;
    loop {
        at = next_boundary(b, at);
        if at >= b.len() {
            return Ok(out);
        }
        if !b.get(at..).is_some_and(|r| r.starts_with(LOCAL)) {
            at = at.saturating_add(4);
            continue;
        }
        let (Some(flags), Some(method), Some(crc), Some(size), Some(name_len), Some(extra)) =
            (u16_at(b, at + 6), u16_at(b, at + 8), u32_at(b, at + 14), u32_at(b, at + 18), u16_at(b, at + 26), u16_at(b, at + 28))
        else {
            return Ok(out);
        };
        let start = at.saturating_add(HEADER + name_len + extra);
        let Some(name) = b.get(at + HEADER..at + HEADER + name_len) else { return Ok(out) };
        let name = String::from_utf8_lossy(name).replace('\\', "/").trim_start_matches('/').to_string();
        if out.len() >= MAX_ENTRIES {
            return Err(over("too many entries"));
        }
        // The size in the header, unless it is written after the data or doesn't lead to a record.
        let sized = usize::try_from(size).ok().and_then(|n| start.checked_add(n)).filter(|end| flags & 8 == 0 && at_boundary(b, *end));
        let end = sized.unwrap_or_else(|| next_boundary(b, start.min(b.len())));
        let raw = b.get(start..end).unwrap_or_default();
        at = end.max(at.saturating_add(4));
        if name.is_empty() || name.ends_with('/') {
            continue;
        }
        let room = MAX_PART.min(MAX_TOTAL.saturating_sub(total));
        let read = match method {
            _ if flags & 1 != 0 => None,
            0 if raw.len() > room => return Err(over("parts too large")),
            0 => Some((raw.to_vec(), true)),
            8 => Some(inflate(raw, room).ok_or_else(|| over("parts too large"))?),
            _ => None,
        };
        let (data, whole) = read.map_or((None, false), |(data, whole)| (Some(data), whole));
        total = total.saturating_add(data.as_ref().map_or(0, Vec::len));
        let intact = whole
            && data.as_ref().is_some_and(|d| {
                let found = crc32(d);
                if flags & 8 == 0 {
                    return found == crc && sized.is_some();
                }
                // Written after the data: behind its signature, or without one (12 bytes).
                let after = b.get(end..).filter(|r| r.starts_with(DESCRIPTOR)).and_then(|r| u32_at(r, 4));
                after == Some(found) || raw.len().checked_sub(12).and_then(|i| u32_at(raw, i)) == Some(found)
            });
        out.push(Entry { name, data: data.filter(|d| intact || !d.is_empty()), intact });
    }
}
