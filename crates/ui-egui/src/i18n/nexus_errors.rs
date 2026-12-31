//! NexusOffice: errors and status messages in the interface language where they are shown.
//!
//! The engine, the file readers, the printing code and the clipboard word their errors in
//! English, and the commands return them as they are: scripts, the control channel and MCP read
//! them (they never see translated text). Upstream shows those errors on the status bar and in
//! dialogs as they are, so a Vietnamese window showed `not available: edit.cut: nothing is
//! selected`. Here they are translated at the moment they are shown:
//!
//! 1. the whole text, when it is a catalog key;
//! 2. else the command error's kind (`not available: `, `bad parameters: `) and the command id
//!    (`edit.cut: `) are taken off, and a leading file path (`C:\…\a.docx: `) is kept aside;
//! 3. what is left is looked up whole, as a system error (`… (os error 5)`), or against the
//!    English templates of [`PATTERNS`] (each a catalog key with `{placeholders}`), whose
//!    `{error}`/`{detail}`/`{why}` parts are translated the same way;
//! 4. [`shown_error`] only: an error nothing matches is put in a sentence of the interface's own
//!    (`Không thực hiện được thao tác này (…)`), with the English kept in brackets, and logged so
//!    its row can be added. [`shown_status`] leaves a status nothing matches as it is: it may not
//!    be an error at all.
//!
//! Text that is already in the interface language (it has letters English doesn't) is shown as it
//! is. Only catalog keys are looked up: file names and other user text are copied, never passed
//! to `t()` (`i18n::t`'s branding invariant). English (and tests, which run in English) gets every
//! text back unchanged. The Vietnamese rows are in [`super::nexus_catalog`].

use super::{Lang, current, fmt, has, isolate_path, tr};

/// The sentence an error nothing matches is put in ([`shown_error`]).
const FALLBACK: &str = "Couldn't complete that ({error})";
/// The sentence a refusal (`not available: …`) nothing matches is put in.
const FALLBACK_OFF: &str = "Not available right now ({reason})";
/// A system error with a known code, and one without.
const SYSTEM_KNOWN: &str = "{reason} (system error {code})";
const SYSTEM_OTHER: &str = "System error: {error}";

/// English templates of errors and statuses the engine, the readers and the clipboard build with
/// values in them, tried in this order (a longer one before a shorter one it starts like). Each
/// is a catalog key: its translation keeps the `{placeholders}`. `{error}`, `{detail}`, `{why}`
/// and `{reason}` are translated in turn; the others (names, numbers, paths) are copied.
pub(super) const PATTERNS: &[&str] = &[
    // Find and Replace.
    "All done. We made {n} replacements.",
    "the Find what text is longer than {n} characters",
    "counts go up to {n}",
    "[{range}] is not in ascending order",
    "no bookmark `{name}`",
    "`{text}` not found",
    // Styles.
    "a style named `{name}` already exists",
    "`{name}` is a built-in style and can't be deleted",
    "`{name}` is a built-in style and can't be renamed",
    "`{name}` is a built-in table style and can't be deleted",
    "`{name}` can't be updated to match the selection",
    "the style {name} is locked in this document",
    // Printing.
    "page {n} doesn't exist; the document has {total} pages",
    "page {n} doesn't exist; the document has {total} page",
    "`{item}` isn't a page or a range like 2-4",
    "`{item}` runs backwards",
    "the printer is not available: {name} (reopen Print to refresh the list)",
    "the print job could not be written: {error}",
    // Opening, saving and renaming files.
    "not a document Nexus Docs can open ({detail})",
    "unsupported format `.{ext}` (not a document or text file)",
    "can't save as `.{ext}`",
    "`{name}` was changed or removed by another program after it was opened or saved here",
    "`{name}` can't keep the document's password: only Word documents (.docx, .docm, .dotx, .dotm) and OpenDocument text files (.odt, .ott) can be saved with one. Remove the password (Encrypt with Password) or export a copy",
    "not a valid zip package: {detail}",
    "missing part: {detail}",
    "malformed XML: {detail}",
    "not a Word document: {detail}",
    "limit exceeded: {detail}",
    "encrypted document: {detail}",
    "Could not rename document: {error}",
    "{error}. Nexus Docs can't create files in this folder. Use Save As to save the document in another folder, or get write access to this folder, then save again.",
    "{error}. This folder doesn't let Nexus Docs create the temporary file a safe save needs, so the existing file was left unchanged. Use Save As to save the document in another folder, or get write access to this folder, then save again.",
    "{error}. Nexus Docs can't create files in this folder. Use Save As to save the document in another folder, or allow Nexus Docs to use this folder in System Settings › Privacy & Security › Files and Folders, then save again.",
    "{error}. This folder doesn't let Nexus Docs create the temporary file a safe save needs, so the existing file was left unchanged. Use Save As to save the document in another folder, or allow Nexus Docs to use this folder in System Settings › Privacy & Security › Files and Folders, then save again.",
    "{error}. The network share removed the old file and did not take the new one. A complete copy of the document was kept at `{path}`",
    "{error}; removing the incomplete new file also failed ({detail})",
    "recovery copy is in use or cannot be locked: {error}",
    // The clipboard and pictures.
    "nothing on the clipboard can be pasted here (it holds {list})",
    "the clipboard picture is too large to paste ({width} × {height} pixels)",
    "the picture on the clipboard couldn't be read: {why}",
    "the picture is too large to copy ({width} × {height} pixels)",
    "{path} is not a regular file",
    "{path} is larger than 200 MB",
    "can't decode the picture: {error}",
    // Fonts.
    "Added {families} ({warning})",
    "Added {families}",
    "Removed {family}",
    "Not installed: {fonts} and {n} more",
    "Not installed: {fonts}",
    "the font file is larger than {n} MB",
    // Layout › Fit One Page.
    "Document fitted to {n} page (font: -{pt} pt, spacing: {percent}%).",
    "Document fitted to {n} pages (font: -{pt} pt, spacing: {percent}%).",
    "Document fitted to {n} page (spacing: {percent}%).",
    "Document fitted to {n} pages (spacing: {percent}%).",
    // Tables.
    "a table can't have more than {n} columns",
    "a table can have at most {n} rows",
    "can't split into {n} rows: the table would get too many rows",
    // Limits, and functions in field codes.
    "at most {n} tab stops",
    "at most {n} sort keys",
    "at most {n} filter rules",
    "a diagram holds at most {n} items",
    "a phonetic guide covers at most {n} characters",
    "a style name has 1 to {n} characters",
    "the document has more than {n} paragraphs",
    "no heading of level {n} to split at",
    "too many objects to group (at most {n})",
    "the pen gallery holds at most {n} pens",
    "page {n} already has {total} ink strokes",
    "{name} takes no arguments",
    "{name} takes one argument",
    "{name} has no numbers to test",
];

/// System errors by their code (`… (os error 5)`): the code's meaning differs between Windows
/// and the other systems.
fn system_reason(code: i64) -> Option<&'static str> {
    if cfg!(windows) {
        Some(match code {
            2 => "the file can't be found",
            3 => "the folder can't be found",
            5 => "access is denied",
            19 => "the disk is write-protected",
            32 | 33 => "the file is being used by another program",
            80 | 183 => "a file with that name already exists",
            112 => "the disk is full",
            123 => "the file name isn't valid",
            206 => "the file name or path is too long",
            _ => return None,
        })
    } else {
        Some(match code {
            1 => "the operation isn't permitted",
            2 => "the file or folder can't be found",
            13 => "access is denied",
            16 => "the file is being used by another program",
            17 => "a file with that name already exists",
            21 => "it is a folder, not a file",
            28 => "the disk is full",
            30 => "the disk is read-only",
            36 => "the file name or path is too long",
            _ => return None,
        })
    }
}

/// `e`, an error, in the interface language (see the module documentation). Never fails: what
/// can't be translated is put in a sentence of the interface's own, the English in brackets.
pub fn shown_error(e: &str) -> String {
    shown(current(), e, true)
}

/// A status message in the interface language when it is one the catalogs know (an engine
/// status, an error); anything else is shown as it is.
pub fn shown_status(s: &str) -> String {
    shown(current(), s, false)
}

/// An error about the file at `path` (a failed open): [`shown_error`] without the path the
/// reader already put in front of it, since the sentence around it names the file.
pub fn shown_file_error(path: &str, e: &str) -> String {
    if current() == Lang::EN {
        return e.to_string();
    }
    let e = e.strip_prefix(path).and_then(|rest| rest.strip_prefix(": ")).unwrap_or(e);
    shown_error(e)
}

/// What a command error's kind says about it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    /// `not available: …`: the command is off.
    Off,
    /// Anything else.
    Failed,
}

fn shown(lang: Lang, e: &str, fallback: bool) -> String {
    if lang == Lang::EN {
        return e.to_string();
    }
    let text = craft_i18n::strip_isolates(e);
    let text = text.trim();
    if text.is_empty() {
        return e.to_string();
    }
    if let Some(v) = exact(lang, text) {
        return capitalised(&v);
    }
    let (kind, rest) = match text.strip_prefix("not available: ") {
        Some(rest) => (Kind::Off, rest),
        None => (Kind::Failed, text.strip_prefix("bad parameters: ").unwrap_or(text)),
    };
    let rest = without_command_id(rest);
    let (path, rest) = split_path(rest);
    if rest.is_empty() || in_interface_language(rest) {
        return e.to_string();
    }
    let core = match core(lang, rest) {
        Some(core) => core,
        None if fallback => match fallen_back(lang, kind, rest) {
            Some(core) => {
                log::warn!("untranslated error ({}): {rest}", lang.code());
                core
            }
            None => return e.to_string(),
        },
        None => return e.to_string(),
    };
    match path {
        Some(path) => format!("{}: {core}", isolate_path(path)),
        None => capitalised(&core),
    }
}

/// `s`'s translation when it is a catalog key, as written or with its first letter's case
/// changed (the engine's reasons start in lower case, some catalog rows in upper case).
fn exact(lang: Lang, s: &str) -> Option<String> {
    let mut tries = vec![s.to_string()];
    let mut chars = s.chars();
    if let Some(first) = chars.next() {
        let rest = chars.as_str();
        tries.push(first.to_lowercase().chain(rest.chars()).collect());
        tries.push(first.to_uppercase().chain(rest.chars()).collect());
    }
    tries.into_iter().find(|t| has(lang, t)).map(|t| tr(lang, &t).to_string())
}

/// The translation of an error with its kind, command id and path already off: whole, as a
/// system error, or by a template. `None` when nothing matches.
fn core(lang: Lang, s: &str) -> Option<String> {
    let s = s.trim();
    if let Some(v) = exact(lang, s) {
        return Some(v);
    }
    if let Some(v) = system_error(lang, s) {
        return Some(v);
    }
    for template in PATTERNS {
        if !has(lang, template) {
            continue;
        }
        let Some(values) = matched(template, s) else { continue };
        let values: Vec<(&str, String)> = values
            .into_iter()
            .map(|(name, value)| {
                let shown = if matches!(name, "error" | "detail" | "why" | "reason") {
                    core(lang, value).unwrap_or_else(|| value.to_string())
                } else {
                    value.to_string()
                };
                (name, shown)
            })
            .collect();
        let args: Vec<(&str, &str)> = values.iter().map(|(n, v)| (*n, v.as_str())).collect();
        return Some(fmt(tr(lang, template), &args));
    }
    None
}

/// `s` as a system error (`Access is denied. (os error 5)`): its meaning by code when known, else
/// the system's own words (in the system's language) after the interface's "System error".
fn system_error(lang: Lang, s: &str) -> Option<String> {
    let body = s.strip_suffix(')')?;
    let at = body.rfind("(os error ")?;
    let code: i64 = body[at + "(os error ".len()..].trim().parse().ok()?;
    let code_text = code.to_string();
    match system_reason(code).filter(|r| has(lang, r) && has(lang, SYSTEM_KNOWN)) {
        Some(reason) => Some(fmt(tr(lang, SYSTEM_KNOWN), &[("reason", tr(lang, reason)), ("code", &code_text)])),
        None => has(lang, SYSTEM_OTHER).then(|| fmt(tr(lang, SYSTEM_OTHER), &[("error", s)])),
    }
}

/// The interface's own sentence for an error nothing matches, the English in it.
fn fallen_back(lang: Lang, kind: Kind, s: &str) -> Option<String> {
    let (template, name) = if kind == Kind::Off { (FALLBACK_OFF, "reason") } else { (FALLBACK, "error") };
    has(lang, template).then(|| fmt(tr(lang, template), &[(name, s)]))
}

/// Extensions of the files a reader's error may start with, never the last part of a command id.
const FILE_EXTENSIONS: &[&str] = &[
    "doc", "docx", "docm", "dot", "dotx", "dotm", "odt", "ott", "fodt", "rtf", "txt", "text", "md", "markdown", "htm", "html", "xhtml", "mht",
    "mhtml", "xml", "json", "pdf", "png", "jpg", "jpeg", "gif", "webp", "bmp", "wmf", "emf", "tif", "tiff", "svg", "csv", "xlsx", "xls", "ods",
    "ttf", "otf", "ttc", "woff", "woff2", "tex", "epub",
];

/// `s` without a leading command id (`edit.cut: nothing is selected`).
fn without_command_id(s: &str) -> &str {
    let Some((head, rest)) = s.split_once(": ") else { return s };
    // A file name (`report.docx: …`) has the same form: its extension tells it apart.
    let file = head.rsplit_once('.').is_some_and(|(_, ext)| FILE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()));
    let is_id = !file
        && head.contains('.')
        && head.starts_with(|c: char| c.is_ascii_lowercase())
        && head.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric()));
    if is_id { rest } else { s }
}

/// A leading file path or file name (`C:\Docs\a.docx: …`, `/home/me/a.docx: …`, `a.docx: …`)
/// and the rest. A path starts from a root (`/`, `\`, `~`, a drive), a bare name ends in an
/// extension; a sentence that only mentions a path in its middle isn't split.
fn split_path(s: &str) -> (Option<&str>, &str) {
    // After a drive's colon (`C:\`), which isn't followed by a space.
    let Some(at) = s.find(": ") else { return (None, s) };
    let head = &s[..at];
    let rooted = head.starts_with(['/', '\\', '~'])
        || head.starts_with("./")
        || head.as_bytes().get(1..3).is_some_and(|b| b[0] == b':' && (b[1] == b'\\' || b[1] == b'/'));
    let bare = !head.contains(['/', '\\'])
        && head
            .rsplit_once('.')
            .is_some_and(|(stem, ext)| !stem.is_empty() && (1..=5).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphanumeric()));
    if rooted || bare { (Some(head), &s[at + 2..]) } else { (None, s) }
}

/// Whether `s` is already in the interface's language: it has letters English doesn't, outside
/// quoted names and paths (`a style named \`Tiêu đề\``, `C:\Tờ trình.docx`).
fn in_interface_language(s: &str) -> bool {
    // Quotes first: a quoted path with spaces is several words, some without a slash.
    let mut quoted: Option<char> = None;
    let mut plain = String::new();
    for c in s.chars() {
        match (quoted, c) {
            (Some(close), c) if c == close => quoted = None,
            (Some(_), _) => {}
            (None, '`' | '"') => quoted = Some(c),
            (None, '“') => quoted = Some('”'),
            (None, c) => plain.push(c),
        }
    }
    let mut words = plain.split_whitespace().filter(|word| !word.contains(['/', '\\']));
    words.any(|word| word.chars().any(|c| c.is_alphabetic() && !c.is_ascii()))
}

/// `s` with its first letter in capitals.
fn capitalised(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The values `s` gives `template`'s `{placeholders}`, if it has the template's form: the text
/// around them as written, each placeholder at least one character. A placeholder before the
/// template's last text takes up to that text's last occurrence (a detail may hold the same
/// words), one before other text up to its first.
fn matched<'t, 's>(template: &'t str, s: &'s str) -> Option<Vec<(&'t str, &'s str)>> {
    // Text and placeholder pieces, in order.
    let mut pieces: Vec<(bool, &str)> = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let close = rest[open..].find('}')? + open;
        if open > 0 {
            pieces.push((false, &rest[..open]));
        }
        pieces.push((true, &rest[open + 1..close]));
        rest = &rest[close + 1..];
    }
    if !rest.is_empty() {
        pieces.push((false, rest));
    }
    let mut out = Vec::new();
    let mut left = s;
    let mut hole: Option<&str> = None;
    let last_text = pieces.iter().rposition(|(is_hole, _)| !is_hole);
    for (i, (is_hole, piece)) in pieces.iter().enumerate() {
        if *is_hole {
            if hole.is_some() {
                return None;
            }
            hole = Some(*piece);
            continue;
        }
        match hole.take() {
            None => left = left.strip_prefix(piece)?,
            Some(name) => {
                let at = if Some(i) == last_text {
                    if i + 1 == pieces.len() {
                        left.len().checked_sub(piece.len()).filter(|at| left.is_char_boundary(*at) && left[*at..] == **piece)?
                    } else {
                        left.rfind(piece)?
                    }
                } else {
                    left.find(piece)?
                };
                if at == 0 {
                    return None;
                }
                out.push((name, &left[..at]));
                left = &left[at + piece.len()..];
            }
        }
    }
    if let Some(name) = hole {
        if left.is_empty() {
            return None;
        }
        out.push((name, left));
        left = "";
    }
    left.is_empty().then_some(out)
}

/// How [`save_failed`]'s sentence begins.
const NOT_SAVED: &str = "Chưa lưu được";

/// Whether `message` is one [`save_failed`] made.
pub fn is_failed_save(message: &str) -> bool {
    message.starts_with(NOT_SAVED)
}

/// Why a save can't be made, when the person can do something about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaveTrouble {
    NoFolder,
    Full,
    Denied,
    Busy,
    /// Windows says "access denied" for a file another program has open, and for a folder that
    /// lets nothing be replaced.
    BusyOrDenied,
}

impl SaveTrouble {
    /// What the system's error `code` means for a save: other numbers on Windows than elsewhere.
    /// `folder`: the new file could not even be made beside the old one.
    fn of(code: i64, windows: bool, folder: bool) -> Option<Self> {
        Some(match (windows, code) {
            // The folder, the drive or the network place it is on is gone.
            (true, 2 | 3 | 15 | 20 | 21 | 53 | 55 | 59 | 64 | 67 | 121 | 1167 | 1222 | 1231 | 1232) | (false, 2 | 6 | 19) => Self::NoFolder,
            (true, 39 | 112) | (false, 28) => Self::Full,
            (true, 5) if !folder => Self::BusyOrDenied,
            (true, 5 | 19) | (false, 1 | 13 | 30) => Self::Denied,
            (true, 32 | 33 | 1224) | (false, 16 | 26) => Self::Busy,
            _ => return None,
        })
    }

    /// Why, and what to do. The commands are named as this app's menus name them.
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::NoFolder => {
                ("không thấy thư mục chứa tệp. Có thể USB đã rút hoặc mất kết nối mạng", "cắm lại rồi bấm Lưu, hoặc dùng Lưu thành để lưu chỗ khác")
            }
            Self::Full => ("ổ đĩa đã đầy", "xóa bớt tệp rồi bấm Lưu, hoặc dùng Lưu thành để lưu sang ổ khác"),
            Self::Denied => ("không được phép ghi vào thư mục này", "dùng Lưu thành để lưu chỗ khác"),
            Self::Busy => ("tệp đang mở ở chương trình khác", "đóng tệp ở đó rồi bấm Lưu, hoặc dùng Lưu thành để lưu chỗ khác"),
            Self::BusyOrDenied => (
                "tệp có thể đang mở ở chương trình khác, hoặc thư mục không cho ghi",
                "đóng tệp ở chương trình kia rồi bấm Lưu, hoặc dùng Lưu thành để lưu chỗ khác",
            ),
        }
    }
}

/// What a save of the file `name` that failed with `error` says in Vietnamese: that it isn't
/// saved, why, that the document is still there, and what to do. `None` for an error the person
/// can't act on, which is said as any other. Without a `name` the file is the one `error` starts
/// with (`{path}: {the system's words} (os error N)`).
pub fn save_failed(name: Option<&str>, error: &str) -> Option<String> {
    if current().code() != "vi" {
        return None;
    }
    said_of_save(name, error, cfg!(windows))
}

fn said_of_save(name: Option<&str>, error: &str, windows: bool) -> Option<String> {
    let at = error.rfind("(os error ")?;
    let (before, rest) = (error.get(..at)?, error.get(at + "(os error ".len()..)?);
    let (code, after) = rest.split_once(')')?;
    // The writer adds advice of its own when the folder refuses the new file, in place of which this says what to do. Any
    // other addition (where a copy was kept, a macOS setting) has to be read.
    let advice = [". Nexus Docs can't create files in this folder. Use Save As", ". This folder doesn't let Nexus Docs create the temporary file"];
    let known = advice.iter().any(|known| after.starts_with(known)) && !after.contains("System Settings");
    if !(known || after.trim_matches(['.', ' ']).is_empty()) {
        return None;
    }
    let (why, what_now) = SaveTrouble::of(code.trim().parse().ok()?, windows, known)?.words();
    log::warn!("a save failed: {error}");
    let path = name.or_else(|| before.rfind(": ").and_then(|end| before.get(..end))).unwrap_or_default();
    // Either separator: a Windows path is written with `\` whatever system reads the message.
    let file = path.rsplit(['/', '\\']).next().unwrap_or_default().trim();
    let file = if file.is_empty() { String::new() } else { format!(" “{file}”") };
    Some(format!("{NOT_SAVED}{file}: {why}. Tài liệu vẫn đang mở: {what_now}."))
}

/// [`shown_error`] for a save of the file `name`: [`save_failed`]'s words when it has some.
pub fn shown_save_error(name: Option<&str>, e: &str) -> String {
    save_failed(name, e).unwrap_or_else(|| shown_error(e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, catalogs_embedded, set_current};

    /// Save on a drive that is gone: the status bar says what to do.
    #[test]
    fn a_save_where_the_folder_is_gone_says_what_to_do() {
        if !catalogs_embedded() {
            return;
        }
        in_vietnamese(|| {
            let session = wordcraft_engine::Session::new(wordcraft_doc::Document::from_text("Nội dung"));
            let mut app = crate::WordApp::new(session, crate::Services::default());
            let gone = std::env::temp_dir().join(format!("nexus-no-such-{}", std::process::id())).join("Báo cáo.docx");
            for id in ["file.save", "file.saveAs"] {
                assert!(app.run(id, serde_json::json!({"path": gone.to_string_lossy()})).is_err());
                let said = app.status_msg.as_ref().map(|(said, _)| said.clone()).unwrap_or_default();
                assert!(said.starts_with("Chưa lưu được “Báo cáo.docx”: không thấy thư mục"), "{id}: {said}");
            }
            assert_eq!(tr(current(), "Save As…"), "Lưu thành…", "the command is named as in the menus");
        });
    }

    /// Whoever pressed Save is told that it isn't saved, why, that the work is still there, and
    /// what to do, whichever system says so in whatever language.
    #[test]
    fn a_failed_save_says_why_and_what_to_do() {
        let says = |code: i64, windows: bool| said_of_save(None, &format!("C:\\Sổ sách\\Sổ quỹ.docx: Lỗi. (os error {code})"), windows);
        for (codes, windows, why, what_now) in [
            (&[2, 3, 15, 21, 53, 55, 64, 67, 1167, 1222][..], true, "không thấy thư mục", "cắm lại"),
            (&[2], false, "không thấy thư mục", "cắm lại"),
            (&[39, 112], true, "đã đầy", "xóa bớt"),
            (&[28], false, "đã đầy", "xóa bớt"),
            (&[19], true, "không được phép ghi", "Lưu thành"),
            (&[5], true, "có thể đang mở ở chương trình khác, hoặc thư mục không cho ghi", "đóng tệp"),
            (&[1, 13, 30], false, "không được phép ghi", "Lưu thành"),
            (&[32, 33], true, "chương trình khác", "đóng tệp"),
        ] {
            for &code in codes {
                let said = says(code, windows).unwrap_or_else(|| panic!("{code} says nothing"));
                assert!(said.starts_with("Chưa lưu được “Sổ quỹ.docx”: "), "{said}");
                assert!(said.contains("Tài liệu vẫn đang mở") && said.contains("Lưu thành"), "{said}");
                assert!(said.contains(why) && said.contains(what_now), "{code}: {said}");
            }
        }
        assert_eq!(says(9999, true), None, "said as any other error");
        assert_eq!(says(5, false), None, "elsewhere 5 is a failing drive");
        // The folder refuses the new file itself: nothing is open anywhere.
        let refused = said_of_save(None, "C:\\Sổ sách\\a.x: Từ chối. (os error 5). Nexus Docs can't create files in this folder. Use Save As to save the document in another folder", true).unwrap_or_default();
        assert!(refused.contains("không được phép ghi vào thư mục") && !refused.contains("chương trình khác"), "{refused}");
        assert_eq!(said_of_save(None, "Sorting isn't allowed", false), None);
        assert!(said_of_save(Some("/a/b.docx"), "No such file (os error 2)", false).is_some_and(|said| said.contains("“b.docx”")));
    }

    /// The writer's own advice makes way for what to do; what has to be read stays.
    #[test]
    fn a_failed_save_keeps_what_the_writer_alone_knows() {
        let says = |after: &str| said_of_save(None, &format!("/a/b.docx: Permission denied (os error 13){after}"), false);
        assert!(says(". Nexus Docs can't create files in this folder. Use Save As to save the document in another folder, or get write access to this folder, then save again.").is_some());
        assert_eq!(
            says(". The network share removed the old file and did not take the new one. A complete copy of the document was kept at `/a/.tmp`"),
            None
        );
        assert_eq!(
            says(
                ". Nexus Docs can't create files in this folder. Use Save As to save the document in another folder, or allow Nexus Docs to use this folder in System Settings › Privacy & Security › Files and Folders, then save again."
            ),
            None
        );
    }

    /// Runs `f` with the interface in Vietnamese, then puts English back.
    fn in_vietnamese(f: impl FnOnce()) {
        let Some(vi) = Lang::from_code("vi") else { panic!("the Vietnamese catalog is embedded") };
        set_current(vi);
        f();
        set_current(Lang::EN);
    }

    /// No command error's English machinery is left in what is shown.
    fn plain(s: &str) -> String {
        craft_i18n::strip_isolates(s)
    }

    #[test]
    fn templates_take_their_values() {
        assert_eq!(matched("no bookmark `{name}`", "no bookmark `Mục 1`"), Some(vec![("name", "Mục 1")]));
        assert_eq!(matched("Added {families} ({warning})", "Added Roboto (no italic)"), Some(vec![("families", "Roboto"), ("warning", "no italic")]));
        assert_eq!(
            matched("not a document Nexus Docs can open ({detail})", "not a document Nexus Docs can open (bad (nested) zip)"),
            Some(vec![("detail", "bad (nested) zip")])
        );
        assert_eq!(matched("Removed {family}", "Removed "), None, "a placeholder holds something");
        assert_eq!(matched("counts go up to {n}", "counts go to 9"), None);
    }

    #[test]
    fn paths_and_command_ids_are_told_apart_from_sentences() {
        assert_eq!(without_command_id("edit.cut: nothing is selected"), "nothing is selected");
        assert_eq!(without_command_id("syntax error: x"), "syntax error: x");
        assert_eq!(without_command_id("report.docx: not a file"), "report.docx: not a file", "a file name isn't a command id");
        assert_eq!(split_path(r"C:\Docs\a.docx: not a file"), (Some(r"C:\Docs\a.docx"), "not a file"));
        assert_eq!(split_path("/home/me/Tờ trình.docx: not a file"), (Some("/home/me/Tờ trình.docx"), "not a file"));
        assert_eq!(split_path("Tờ trình.docx: not a file"), (Some("Tờ trình.docx"), "not a file"));
        assert_eq!(split_path(r"Không mở được C:\a.docx: lỗi").0, None, "a sentence that names a path isn't one");
        assert!(in_interface_language("chưa chọn gì"));
        assert!(!in_interface_language("a style named `Tiêu đề` already exists"));
    }

    /// The errors a Vietnamese window used to show in English come out in Vietnamese: no
    /// command-error prefix, no command id, no doubled path, no English sentence.
    #[test]
    fn real_errors_show_in_vietnamese() {
        if !catalogs_embedded() {
            return;
        }
        in_vietnamese(|| {
            for raw in [
                "not available: edit.cut: nothing is selected",
                "bad parameters: Enter a valid document name (up to 200 characters, without path separators).",
                "not available: text.insert: the document is protected (read only)",
                "bad parameters: type the pages to print, like 1-3, 5",
                "bad parameters: page 9 doesn't exist; the document has 3 pages",
                "no matches",
                "nothing to repeat",
            ] {
                let shown = plain(&shown_error(raw));
                assert_ne!(shown, raw, "{raw:?} is translated");
                assert!(!shown.contains("not available") && !shown.contains("bad parameters") && !shown.contains("edit.cut"), "{raw:?} → {shown:?}");
                assert!(in_interface_language(&shown), "{raw:?} → {shown:?}");
            }
            // A save refused by the system: the path once, the system's words by their code.
            let path = r"C:\Hồ sơ\Tờ trình.docx";
            let raw = format!(
                "{path}: Access is denied. (os error 5). Nexus Docs can't create files in this folder. Use Save As to save the document in another folder, or get write access to this folder, then save again."
            );
            let shown = plain(&shown_error(&raw));
            assert_eq!(shown.matches(path).count(), 1, "{shown:?}");
            assert!(!shown.contains("Use Save As") && !shown.contains("can't create"), "{shown:?}");
            assert!(shown.contains('5'), "the system's code stays: {shown:?}");
            // A network share that lost the old file: where the copy is, spaces and marks and all.
            let copy = "/mnt/Hồ sơ/Tờ trình.docx.tmp";
            let shown = plain(&shown_error(&format!(
                "{path}: Device or resource busy (os error 16). The network share removed the old file and did not take the new one. A complete copy of the document was kept at `{copy}`"
            )));
            assert!(shown.contains(copy) && shown.contains("Ổ mạng") && !shown.contains("removed"), "{shown:?}");
            // AutoSave stopped by another program's change, for a name with marks.
            let shown = plain(&shown_error("`Tờ trình.docx` was changed or removed by another program after it was opened or saved here"));
            assert!(shown.contains("Tờ trình.docx") && shown.contains("chương trình khác"), "{shown:?}");
            // A failed open quoted by a sentence that names the file: the file once.
            let raw = format!("{path}: not a document Nexus Docs can open (not a valid zip package: invalid Zip archive)");
            let shown = plain(&shown_file_error(path, &raw));
            assert!(!shown.contains(path), "the sentence around it names the file: {shown:?}");
            assert!(shown.starts_with("Nexus Docs") || in_interface_language(&shown), "{shown:?}");
            // An error no row knows: the interface's own sentence, the English kept in brackets.
            let odd = "the frobnicator jammed";
            let shown = plain(&shown_error(odd));
            assert!(shown.contains(odd) && shown.find(odd) > Some(0), "{shown:?}");
            assert!(in_interface_language(&shown[..shown.find(odd).unwrap_or(0)]), "{shown:?}");
            // A status nothing knows (not necessarily an error) stays as it is, and so does
            // Vietnamese text.
            assert_eq!(shown_status(odd), odd);
            assert_eq!(shown_error("Không mở được tệp"), "Không mở được tệp");
        });
        // English keeps every text as it is.
        assert_eq!(shown_error("not available: edit.cut: nothing is selected"), "not available: edit.cut: nothing is selected");
    }

    /// Every reason in the engine's sources for a command that failed or isn't available has its
    /// Vietnamese, so none shows in English. Reasons with values in them are [`PATTERNS`]' own.
    #[test]
    fn every_reason_a_command_gives_is_translated() {
        if !catalogs_embedded() {
            return;
        }
        let mut dirs = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/src")];
        let mut reasons = std::collections::BTreeSet::new();
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                let source = std::fs::read_to_string(&path).unwrap_or_default();
                for kind in ["Error::Failed(\"", "Error::Disabled(\""] {
                    for call in source.split(kind).skip(1) {
                        let why = call.split('"').next().unwrap_or_default();
                        if !why.contains(['`', '{', '\\']) {
                            reasons.insert(why.to_string());
                        }
                    }
                }
            }
        }
        assert!(reasons.len() > 100, "the engine's reasons were found: {}", reasons.len());
        in_vietnamese(|| {
            let english: Vec<&String> = reasons.iter().filter(|r| plain(&shown_error(r)).contains(r.as_str())).collect();
            assert!(english.is_empty(), "no Vietnamese for {english:#?}");
        });
    }

    /// A merge refused because the file can't keep the password: the file's name, Vietnamese too,
    /// stays, and the rest is translated.
    #[test]
    fn a_password_a_file_cant_keep_shows_in_vietnamese() {
        if !catalogs_embedded() {
            return;
        }
        let mut s = wordcraft_engine::Session::new(wordcraft_doc::Document::new());
        s.password = Some(wordcraft_engine::Password::new("fixture-pw"));
        let raw = wordcraft_engine::cmd::file::check_keeps_password(&s, "Tờ trình.txt").unwrap_err();
        in_vietnamese(|| {
            let shown = plain(&shown_error(&format!("bad parameters: {raw}")));
            assert!(shown.contains("Tờ trình.txt") && shown.contains("mật khẩu") && !shown.contains("can't"), "{shown:?}");
        });
    }

    /// Every template has its Vietnamese row (else it would never be used), with its placeholders.
    #[test]
    fn every_template_has_a_vietnamese_row() {
        if !catalogs_embedded() {
            return;
        }
        let vi = Lang::from_code("vi").expect("the Vietnamese catalog is embedded");
        for t in PATTERNS.iter().chain(&[FALLBACK, FALLBACK_OFF, SYSTEM_KNOWN, SYSTEM_OTHER]) {
            assert!(has(vi, t), "{t:?} has no Vietnamese row");
        }
        for code in [1, 2, 3, 5, 13, 17, 19, 21, 28, 30, 32, 36, 80, 112, 123, 206] {
            if let Some(r) = system_reason(code) {
                assert!(has(vi, r), "{r:?} has no Vietnamese row");
            }
        }
    }
}
