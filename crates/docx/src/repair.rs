//! NexusOffice: opening a damaged `.docx` with what can still be read of it: a package cut short,
//! entries that fail their checksum, XML broken in the middle, parts that are gone. [`repair`]
//! rebuilds a sound package in memory and gives it to the ordinary reader, so everything that
//! limits the reader limits this too. The file itself is never touched.

use std::collections::{BTreeMap, BTreeSet};

use craft_xml::{El, Local};
use wordcraft_doc::{Document, StoryRef};

use crate::{DocxError, ReadOptions};

mod mend;
mod scan;

const PACKAGE_RELS: &str = "_rels/.rels";
const CONTENT_TYPES: &str = "[content_types].xml";
const RELS_XMLNS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const REL_BASE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";

/// How a part was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LossKind {
    /// The file refers to the part but doesn't have it.
    Missing,
    /// The part is there but nothing of it could be used.
    Unreadable,
    /// The part was damaged: what could be read of it was kept.
    Partial,
}

impl LossKind {
    /// The name commands report it by.
    pub fn code(self) -> &'static str {
        match self {
            LossKind::Missing => "missing",
            LossKind::Unreadable => "unreadable",
            LossKind::Partial => "partial",
        }
    }
}

/// A part of a damaged file that was lost, wholly or in part.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Loss {
    /// The part's name in the package (`word/styles.xml`), at most 256 characters of it.
    pub part: String,
    pub kind: LossKind,
}

fn loss(part: &str, kind: LossKind) -> Loss {
    Loss { part: part.chars().filter(|c| !c.is_control()).take(256).collect(), kind }
}

/// Most losses reported for one file.
const MAX_LOSSES: usize = 1000;

fn report(losses: BTreeSet<Loss>) -> Vec<Loss> {
    losses.into_iter().take(MAX_LOSSES).collect()
}

/// The parts of a package by lower-case name (part names are case-insensitive), with the name as
/// stored.
type Parts = BTreeMap<String, (String, Vec<u8>)>;

fn is_xml(lower: &str) -> bool {
    lower.ends_with(".xml") || lower.ends_with(".rels")
}

fn rels_of(part: &str) -> String {
    match part.rsplit_once('/') {
        Some((dir, file)) => format!("{dir}/_rels/{file}.rels"),
        None => format!("_rels/{part}.rels"),
    }
}

/// The part name `target` stands for in the relationships part `rels` (`word/_rels/x.xml.rels`).
fn resolve(rels: &str, target: &str) -> String {
    let base = rels.rsplit_once("_rels/").map_or("", |(dir, _)| dir);
    let mut out: Vec<&str> = if target.starts_with('/') { Vec::new() } else { base.split('/').filter(|s| !s.is_empty()).collect() };
    for step in target.split(['/', '\\']) {
        match step {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            name => out.push(name),
        }
    }
    out.join("/")
}

/// An internal relationship: its type's last word and the part it names.
struct Link {
    kind: String,
    part: String,
}

fn links(rels: &str, xml: &[u8]) -> Vec<Link> {
    let Ok(root) = craft_xml::Options::local().parse(xml) else { return Vec::new() };
    let internal = |r: &&El| !r.attr("TargetMode").is_some_and(|m| m.eq_ignore_ascii_case("External"));
    root.children(Local("Relationship"))
        .filter(internal)
        .filter_map(|r| {
            let target = r.attr("Target")?.split('#').next()?;
            // Some programs write a picture they left out as a link to "NULL".
            if target.is_empty() || target.rsplit('/').next() == Some("NULL") {
                return None;
            }
            let kind = r.attr("Type").unwrap_or("").rsplit('/').next().unwrap_or("").to_string();
            Some(Link { kind, part: resolve(rels, target) })
        })
        .collect()
}

/// Relationships whose part a reader misses: without it the document looks or reads otherwise.
/// Others (printer settings, thumbnails) are often left dangling by programs, at no loss.
const NEEDED: &[&str] = &["styles", "numbering", "header", "footer", "footnotes", "endnotes", "comments", "image"];

fn has(parts: &Parts, part: &str) -> bool {
    let lower = part.to_ascii_lowercase();
    parts.contains_key(&lower) || (lower.contains('%') && parts.contains_key(&percent_decoded(&lower)))
}

fn percent_decoded(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let mut rest = s.as_bytes();
    while let Some((&b, tail)) = rest.split_first() {
        let hex = (b == b'%').then(|| tail.get(..2)).flatten().and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(hex.unwrap_or(b));
        rest = if hex.is_some() { tail.get(2..).unwrap_or_default() } else { tail };
    }
    String::from_utf8_lossy(&out).to_ascii_lowercase()
}

/// The parts the main story's relationships name that `parts` doesn't have.
fn dangling(parts: &Parts, losses: &mut BTreeSet<Loss>) {
    for (lower, (name, xml)) in parts.iter().filter(|(lower, _)| lower.ends_with(".rels")) {
        if lower == PACKAGE_RELS {
            continue;
        }
        for link in links(name, xml) {
            if NEEDED.contains(&link.kind.as_str()) && !has(parts, &link.part) {
                losses.insert(loss(&link.part, LossKind::Missing));
            }
        }
    }
}

/// [`crate::read_with`], which leaves out the parts it can't read without a word, and what was
/// lost that way: saving would make the loss final. Nothing for a sound file or an encrypted one.
pub fn read_checked(bytes: &[u8], opts: &ReadOptions) -> Result<(Document, Vec<Loss>), DocxError> {
    let mut shared = crate::read_shared(bytes, opts)?;
    let skipped = std::mem::take(&mut shared.skipped_parts);
    let doc = crate::from_shared_model(shared)?;
    Ok((doc, damage(bytes, &skipped)))
}

/// The entries the reader `skipped`, the parts that are missing, and the small parts (styles,
/// headers, notes…) whose XML ends early. The main part is read strictly and pictures were
/// checked by the reader, so neither, the bulk of a file, is read a second time.
fn damage(bytes: &[u8], skipped: &[String]) -> Vec<Loss> {
    let limits = craft_zip::Limits { max_entries: scan::MAX_ENTRIES as u64, max_total_bytes: scan::MAX_TOTAL as u64 };
    let Ok(mut zip) = craft_zip::Archive::open(bytes, limits) else { return Vec::new() };
    let names: Vec<String> = zip.names().map(|n| n.into_owned()).filter(|n| !n.ends_with('/')).collect();
    let mut losses: BTreeSet<Loss> = skipped.iter().map(|name| loss(name, LossKind::Unreadable)).collect();
    let mut parts = Parts::new();
    for stored in names {
        let name = stored.replace('\\', "/").trim_start_matches('/').to_string();
        let lower = name.to_ascii_lowercase();
        let is_rels = lower.ends_with(".rels");
        let checked = is_rels || (lower.starts_with("word/") && lower.ends_with(".xml") && lower != "word/document.xml");
        let data = if checked && !skipped.contains(&name) { zip.read(&stored, scan::MAX_PART as u64).ok().flatten() } else { None };
        if data.as_deref().is_some_and(|d| !mend::whole(d)) {
            losses.insert(loss(&name, LossKind::Partial));
        }
        // Only relationships are looked into below; a skipped part is named once, not as missing.
        parts.insert(lower, (name, data.filter(|_| is_rels).unwrap_or_default()));
    }
    dangling(&parts, &mut losses);
    report(losses)
}

/// Every part that can be read, mended where it was broken.
fn salvage(bytes: &[u8], losses: &mut BTreeSet<Loss>) -> Option<Parts> {
    let mut parts = Parts::new();
    let mut lost: BTreeMap<String, String> = BTreeMap::new();
    let mut partial: BTreeSet<String> = BTreeSet::new();
    for entry in scan::entries(bytes).ok()? {
        let lower = entry.name.to_ascii_lowercase();
        // A repeated name: the first copy that is whole.
        if parts.contains_key(&lower) && !(partial.contains(&lower) && entry.intact) {
            continue;
        }
        let sound = entry.intact && (!is_xml(&lower) || entry.data.as_deref().is_some_and(mend::well_formed));
        let data = match entry.data {
            Some(data) if sound => Some(data),
            Some(data) if is_xml(&lower) => mend::mend(&data).filter(|d| mend::well_formed(d)),
            // Half a picture or font can't be told from a whole one: left out.
            _ => None,
        };
        let Some(data) = data else {
            lost.insert(lower, entry.name);
            continue;
        };
        if sound {
            partial.remove(&lower);
        } else {
            partial.insert(lower.clone());
        }
        parts.insert(lower, (entry.name, data));
    }
    for name in lost.iter().filter(|(lower, _)| !parts.contains_key(*lower)).map(|(_, name)| name) {
        losses.insert(loss(name, LossKind::Unreadable));
    }
    for name in partial.iter().filter_map(|lower| parts.get(lower)).map(|(name, _)| name) {
        losses.insert(loss(name, LossKind::Partial));
    }
    // A package cut short lists in its content types the parts that were behind the cut.
    if let Some((_, types)) = parts.get(CONTENT_TYPES)
        && let Ok(root) = craft_xml::Options::local().parse(types)
    {
        for part in root.children(Local("Override")).filter_map(|o| o.attr("PartName")) {
            let part = part.trim_start_matches('/');
            if !has(&parts, part) && !lost.contains_key(&part.to_ascii_lowercase()) {
                losses.insert(loss(part, LossKind::Missing));
            }
        }
    }
    let mut missing = BTreeSet::new();
    dangling(&parts, &mut missing);
    losses.extend(missing.into_iter().filter(|l| !lost.contains_key(&l.part.to_ascii_lowercase())));
    Some(parts)
}

fn rels_xml(links: &[(&str, String)]) -> Vec<u8> {
    let mut xml = format!(r#"<Relationships xmlns="{RELS_XMLNS}">"#);
    for (i, (kind, target)) in links.iter().enumerate() {
        let target = target.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
        xml.push_str(&format!(r#"<Relationship Id="nxr{i}" Type="{REL_BASE}{kind}" Target="/{target}"/>"#));
    }
    xml.push_str("</Relationships>");
    xml.into_bytes()
}

/// The parts found by their usual names, when the main part's own relationships are gone.
/// Pictures, headers and footers are linked by id, which nothing else in the file gives back.
const USUAL: &[(&str, &str)] = &[
    ("styles", "word/styles.xml"),
    ("numbering", "word/numbering.xml"),
    ("settings", "word/settings.xml"),
    ("fontTable", "word/fonttable.xml"),
    ("theme", "word/theme/theme1.xml"),
    ("footnotes", "word/footnotes.xml"),
    ("endnotes", "word/endnotes.xml"),
    ("comments", "word/comments.xml"),
];

/// Puts back the relationships the reader finds the text by.
fn relink(parts: &mut Parts, losses: &mut BTreeSet<Loss>) -> Option<()> {
    let root = parts.get(PACKAGE_RELS).map(|(name, xml)| links(name, xml)).unwrap_or_default();
    let named = root.iter().find(|l| l.kind == "officeDocument").map(|l| l.part.to_ascii_lowercase()).filter(|p| parts.contains_key(p));
    let main = match named {
        Some(main) => main,
        None => {
            let is_main = |xml: &[u8]| craft_xml::Options::local().first_start(xml, Local("document")).is_some();
            let mut texts = parts.iter().filter(|(lower, (_, xml))| lower.ends_with(".xml") && !lower.contains("glossary") && is_main(xml));
            let (lower, name) = texts.next().map(|(lower, (name, _))| (lower.clone(), name.clone()))?;
            let missing = !parts.contains_key(PACKAGE_RELS);
            parts.insert(PACKAGE_RELS.into(), (PACKAGE_RELS.into(), rels_xml(&[("officeDocument", name)])));
            if missing {
                losses.insert(loss(PACKAGE_RELS, LossKind::Missing));
            }
            lower
        }
    };
    let rels = rels_of(&main);
    if !parts.contains_key(&rels) {
        let found: Vec<(&str, String)> = USUAL.iter().filter_map(|(kind, part)| parts.get(*part).map(|(name, _)| (*kind, name.clone()))).collect();
        parts.insert(rels.clone(), (rels.clone(), rels_xml(&found)));
        if !losses.iter().any(|l| l.part.eq_ignore_ascii_case(&rels)) {
            losses.insert(loss(&rels, LossKind::Missing));
        }
    }
    Some(())
}

fn has_text(doc: &Document) -> bool {
    let parts = doc.parts.keys().map(|id| StoryRef::Part(*id));
    std::iter::once(StoryRef::Body).chain(parts).any(|s| doc.plain_text(s).chars().any(char::is_alphanumeric))
}

/// Reads what is left of the damaged package `bytes`, and says what was lost: nothing when only
/// the zip's own directory was. `None` when no text can be read, or when the reader refuses what
/// is left too (another kind of file, one over its limits).
pub fn repair(bytes: &[u8], opts: &ReadOptions) -> Option<(Document, Vec<Loss>)> {
    let mut losses = BTreeSet::new();
    let mut parts = salvage(bytes, &mut losses)?;
    relink(&mut parts, &mut losses)?;
    let mut zip = craft_zip::Writer::new();
    for (name, data) in parts.values() {
        zip.add(name, data, craft_zip::Compression::Stored).ok()?;
    }
    drop(parts);
    let doc = crate::read_with(&zip.finish().ok()?, opts).ok().filter(has_text)?;
    Some((doc, report(losses)))
}
