//! Makes a broken XML part well-formed again, keeping what can be read: tags left open are closed,
//! end tags that close nothing are dropped, and markup that isn't any becomes text or goes.

/// Deepest nesting kept; the reader refuses more than 256.
const MAX_DEPTH: usize = 250;
/// Most attributes kept on one tag (each is compared with the others).
const MAX_ATTRS: usize = 256;

/// Is `xml` well-formed? A part over the reader's limits is not "damaged", so it says yes.
pub(super) fn well_formed(xml: &[u8]) -> bool {
    reads(xml, &craft_xml::Options::default().strict())
}

/// Can the reader, which forgives small faults in every part but the main one, read all of `xml`?
/// Not when its tags don't match or it ends in the middle.
pub(super) fn whole(xml: &[u8]) -> bool {
    reads(xml, &craft_xml::Options { strict_end_tags: true, ..craft_xml::Options::default() })
}

fn reads(xml: &[u8], options: &craft_xml::Options) -> bool {
    let text = craft_xml::to_utf8(xml);
    let mut events = options.events(&text);
    let mut any = false;
    loop {
        match events.next() {
            Ok(Some(_)) => any = true,
            Ok(None) => return any,
            Err(e) => return e.is_limit(),
        }
    }
}

/// What holds paragraphs and tables: a paragraph inside one of these is not inside an outer one.
const HOLDERS: &[&str] =
    &["w:body", "w:tc", "w:txbxContent", "w:hdr", "w:ftr", "w:footnote", "w:endnote", "w:comment", "w:docPartBody", "w:sdtContent"];

/// Elements still open that a start of `name` shows to have lost their end tag, and the elements
/// past which none is looked for.
fn ended_by(name: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    match name {
        "w:p" | "w:tbl" => Some((&["w:p", "w:tbl"], HOLDERS)),
        "w:tr" => Some((&["w:tr"], &["w:tbl"])),
        "w:tc" => Some((&["w:tc"], &["w:tbl"])),
        "w:r" => Some((&["w:r"], &["w:p", "w:rt", "w:rubyBase", "w:txbxContent"])),
        _ => None,
    }
}

#[derive(Default)]
struct Out<'a> {
    xml: String,
    open: Vec<&'a str>,
}

impl<'a> Out<'a> {
    fn close_to(&mut self, depth: usize) {
        while self.open.len() > depth
            && let Some(name) = self.open.pop()
        {
            self.xml.push_str("</");
            self.xml.push_str(name);
            self.xml.push('>');
        }
    }

    fn text(&mut self, text: &str) {
        if !self.open.is_empty() {
            escape_into(&mut self.xml, text);
        }
    }

    fn start(&mut self, name: &'a str, attrs: &'a str, empty: bool) -> bool {
        if let Some((lost, stops)) = ended_by(name) {
            let inner = self.open.iter().enumerate().rev().take_while(|(_, n)| !stops.contains(n));
            if let Some((depth, _)) = inner.filter(|(_, n)| lost.contains(n)).last() {
                self.close_to(depth);
            }
        }
        self.xml.push('<');
        self.xml.push_str(name);
        write_attrs(&mut self.xml, attrs);
        self.xml.push_str(if empty { "/>" } else { ">" });
        if !empty {
            self.open.push(name);
        }
        self.open.len() <= MAX_DEPTH
    }

    fn end(&mut self, name: &str) {
        if let Some(depth) = self.open.iter().rposition(|n| *n == name) {
            self.close_to(depth);
        }
    }
}

/// Is `s` (what follows a `&`) the rest of an entity reference XML knows?
fn is_entity(s: &str) -> bool {
    let Some(name) = s.get(..s.len().min(12)).or(Some(s)).and_then(|h| h.split_once(';')).map(|(name, _)| name) else { return false };
    if let Some(hex) = name.strip_prefix("#x") {
        return u32::from_str_radix(hex, 16).ok().and_then(char::from_u32).is_some_and(is_xml_char);
    }
    if let Some(dec) = name.strip_prefix('#') {
        return dec.parse::<u32>().ok().and_then(char::from_u32).is_some_and(is_xml_char);
    }
    ["amp", "lt", "gt", "quot", "apos"].contains(&name)
}

fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r') || (c >= ' ' && !matches!(c, '\u{FFFE}' | '\u{FFFF}'))
}

fn escape_into(out: &mut String, text: &str) {
    for (i, c) in text.char_indices().filter(|(_, c)| is_xml_char(*c)) {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' if !text.get(i + 1..).is_some_and(is_entity) => out.push_str("&amp;"),
            c => out.push(c),
        }
    }
}

fn name_len(s: &str) -> usize {
    if !s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
        return 0;
    }
    s.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '-' | '.'))).unwrap_or(s.len())
}

/// The attributes of `s` that are whole: `name="value"`, each name once.
fn write_attrs(out: &mut String, mut s: &str) {
    let mut seen: Vec<&str> = Vec::new();
    while seen.len() < MAX_ATTRS {
        let Some(at) = s.find(|c: char| c.is_ascii_alphabetic() || c == '_') else { return };
        s = s.get(at..).unwrap_or_default();
        let (name, rest) = s.split_at(name_len(s));
        let value = rest.trim_start().strip_prefix('=').map(str::trim_start).and_then(|v| {
            let quote = v.chars().next().filter(|c| matches!(c, '"' | '\''))?;
            v.get(1..)?.split_once(quote).map(|(value, rest)| (quote, value, rest))
        });
        let Some((quote, value, rest)) = value else {
            s = rest;
            continue;
        };
        s = rest;
        if name.is_empty() || name.ends_with(':') || seen.contains(&name) {
            continue;
        }
        seen.push(name);
        out.push(' ');
        out.push_str(name);
        out.push('=');
        out.push(quote);
        escape_into(out, value);
        out.push(quote);
    }
}

/// Where the tag whose name ends at the start of `s` ends: the position of its `>`. A `>` in a
/// quoted value is part of it, unless a `<` shows that the closing quote is lost.
fn tag_end(s: &str) -> Option<usize> {
    let mut quote = None;
    let mut first = None;
    for (i, b) in s.bytes().enumerate() {
        match (b, quote) {
            (b'<', _) => return first,
            (b'>', None) => return Some(i),
            (b'>', Some(_)) => first = first.or(Some(i)),
            (b'"' | b'\'', None) => quote = Some(b),
            (q, Some(open)) if q == open => quote = None,
            _ => {}
        }
    }
    first
}

/// `xml` with what is broken in it mended. `None` when no element is left, or when it is nested
/// too deep.
pub(super) fn mend(xml: &[u8]) -> Option<Vec<u8>> {
    let utf8 = craft_xml::to_utf8(xml);
    let text = String::from_utf8_lossy(&utf8);
    let mut s: &str = text.trim_start_matches('\u{FEFF}');
    let mut out = Out::default();
    out.xml.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    let head = out.xml.len();
    // What follows the delimiter `end`, or nothing when the part ends first.
    let after = |s: &'_ str, end: &str| s.find(end).map_or(s.len(), |i| i + end.len());
    while let Some(at) = s.find('<') {
        let (before, rest) = s.split_at(at);
        out.text(before);
        let tag = rest.get(1..).unwrap_or_default();
        if let Some(name) = tag.strip_prefix('/') {
            let name = name.get(..name_len(name)).unwrap_or_default();
            // An end tag needs no `>`: its name says it all.
            let used = 2 + name.len();
            let tail = rest.get(used..).unwrap_or_default();
            s = tail.trim_start().strip_prefix('>').unwrap_or(tail);
            out.end(name);
            if out.open.is_empty() && out.xml.len() > head {
                break;
            }
            continue;
        }
        let skipped = if tag.starts_with("!--") {
            Some("-->")
        } else if tag.starts_with('?') {
            Some("?>")
        } else if tag.starts_with("![CDATA[") {
            let body = tag.get(8..).unwrap_or_default();
            let body = body.split("]]>").next().unwrap_or_default();
            out.text(&body.replace('&', "&amp;"));
            Some("]]>")
        } else if tag.starts_with('!') {
            Some(">")
        } else {
            None
        };
        if let Some(end) = skipped {
            s = rest.get(after(rest, end)..).unwrap_or_default();
            continue;
        }
        let n = name_len(tag);
        let (name, tail) = tag.split_at(n);
        if n == 0 || name.ends_with(':') {
            // Not markup: a `<` that should have been escaped.
            out.text("<");
            s = tag;
            continue;
        }
        let Some(end) = tag_end(tail) else {
            // The tag itself is cut: go on at the next one.
            s = tail.find('<').and_then(|i| tail.get(i..)).unwrap_or_default();
            continue;
        };
        let attrs = tail.get(..end).unwrap_or_default();
        let empty = attrs.ends_with('/');
        s = tail.get(end + 1..).unwrap_or_default();
        if !out.start(name, attrs.strip_suffix('/').unwrap_or(attrs), empty) {
            return None;
        }
        if out.open.is_empty() {
            break;
        }
    }
    if !out.open.is_empty() && !s.contains('<') {
        out.text(s);
    }
    out.close_to(0);
    (out.xml.len() > head).then(|| out.xml.into_bytes())
}
