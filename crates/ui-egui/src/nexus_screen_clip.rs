//! NexusOffice: Insert › Illustrations › Screenshot, as a screen clipping (`insert.screenshot`).
//!
//! The operating system's own clipping tool takes the picture and puts it on the clipboard
//! (Windows: the Snipping Tool's screen clip; macOS: `screencapture`; Linux: `gnome-screenshot`
//! or `spectacle`). The document waits for a new picture there and inserts it. This window never
//! reads the screen itself; a clipping the person cancels inserts nothing, and after
//! [`WAIT_MS`] the wait ends with a message.

use std::hash::{Hash, Hasher};

use serde_json::{Value, json};

use crate::WordApp;
use crate::paste_picture::ClipboardPicture;

/// How long the document waits for the clipping, in milliseconds.
pub(crate) const WAIT_MS: f64 = 120_000.0;
/// How often the clipboard is looked at while waiting, in milliseconds.
const POLL_MS: f64 = 400.0;

/// A clipping being taken: when the wait ends, when to look next, and what the clipboard held
/// before (so the picture that was already there isn't taken for the clipping).
#[derive(Clone, Debug)]
pub(crate) struct Waiting {
    pub(crate) until: f64,
    pub(crate) next: f64,
    pub(crate) before: Option<u64>,
}

/// What identifies a clipboard picture: a hash of its pixels or bytes.
fn fingerprint(p: &ClipboardPicture) -> Option<u64> {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    match p {
        ClipboardPicture::Pixels { width, height, rgba } => (width, height, rgba).hash(&mut h),
        ClipboardPicture::Encoded(bytes) => bytes.hash(&mut h),
        ClipboardPicture::Files(_) | ClipboardPicture::Unreadable(_) => return None,
    }
    Some(h.finish())
}

fn clipboard_fingerprint(app: &WordApp) -> Option<u64> {
    app.services.clipboard_picture.as_ref().and_then(|read| read()).as_ref().and_then(fingerprint)
}

/// Opens the system's clipping tool, or says why it can't.
#[cfg(not(target_arch = "wasm32"))]
fn open_clipping_tool() -> Result<(), String> {
    use std::process::{Command, Stdio};
    let tries: &[(&str, &[&str])] = if cfg!(target_os = "windows") {
        &[("explorer.exe", &["ms-screenclip:"])]
    } else if cfg!(target_os = "macos") {
        &[("screencapture", &["-i", "-c"])]
    } else {
        &[("gnome-screenshot", &["-a", "-c"]), ("spectacle", &["-b", "-r", "-c"])]
    };
    for (program, args) in tries {
        if Command::new(program).args(*args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok() {
            return Ok(());
        }
    }
    Err(tl!("No screen clipping tool was found on this computer.").to_string())
}

#[cfg(target_arch = "wasm32")]
fn open_clipping_tool() -> Result<(), String> {
    Err(tl!("Screen clipping works in the desktop app.").to_string())
}

/// Starts a screen clipping: notes the clipboard, opens the system's tool and waits.
pub(crate) fn start(app: &mut WordApp) -> Result<Value, String> {
    if app.services.clipboard_picture.is_none() {
        return Err(tl!("Screen clipping works in the desktop app.").to_string());
    }
    let before = clipboard_fingerprint(app);
    open_clipping_tool().inspect_err(|e| app.status_error(e))?;
    let now = crate::now_ms();
    app.screen_clip = Some(Waiting { until: now + WAIT_MS, next: now + POLL_MS, before });
    app.status_long(tl!("Select an area of the screen; it is inserted here."));
    Ok(json!({"pending": "screenClipping"}))
}

/// While a clipping is being taken: inserts the new clipboard picture once it is there.
pub(crate) fn poll(app: &mut WordApp, ctx: &egui::Context) {
    let Some(w) = app.screen_clip.clone() else { return };
    let now = crate::now_ms();
    ctx.request_repaint_after(std::time::Duration::from_millis(POLL_MS as u64));
    if now < w.next {
        return;
    }
    let current = clipboard_fingerprint(app);
    if current.is_some() && current != w.before {
        app.screen_clip = None;
        match crate::paste_picture::paste(app) {
            Some(Ok(_)) => app.status(tl!("Screen clipping inserted").to_string()),
            Some(Err(_)) => {}
            None => app.status_error(tl!("The screen clipping couldn't be inserted.")),
        }
        return;
    }
    if now > w.until {
        app.screen_clip = None;
        app.status(tl!("No screen clipping was taken.").to_string());
        return;
    }
    if let Some(w) = app.screen_clip.as_mut() {
        w.next = now + POLL_MS;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn pixels(v: u8) -> ClipboardPicture {
        ClipboardPicture::Pixels { width: 2, height: 2, rgba: vec![v; 16] }
    }

    /// A clipping inserts the new picture, not the one the clipboard already held, and only once.
    #[test]
    fn a_clipping_inserts_the_new_clipboard_picture() {
        let clip = Rc::new(RefCell::new(10u8));
        let mut a = WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default());
        let read = clip.clone();
        a.services.clipboard_picture = Some(Box::new(move || Some(pixels(*read.borrow()))));
        let before = clipboard_fingerprint(&a);
        a.screen_clip = Some(Waiting { until: crate::now_ms() + WAIT_MS, next: 0.0, before });
        let ctx = egui::Context::default();
        // An insert is one more step to undo.
        let pictures = |a: &WordApp| a.session.undo_labels().len();
        let at_start = pictures(&a);
        poll(&mut a, &ctx);
        assert_eq!(pictures(&a), at_start, "the picture already there is not the clipping");
        assert!(a.screen_clip.is_some(), "still waiting");
        *clip.borrow_mut() = 200;
        if let Some(w) = a.screen_clip.as_mut() {
            w.next = 0.0;
        }
        poll(&mut a, &ctx);
        assert!(pictures(&a) > at_start, "the clipping is inserted");
        assert!(a.screen_clip.is_none(), "and the wait is over");
    }

    /// The wait ends with a message when nothing comes.
    #[test]
    fn a_clipping_that_never_comes_ends_the_wait() {
        let mut a = WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default());
        a.services.clipboard_picture = Some(Box::new(|| None));
        a.screen_clip = Some(Waiting { until: crate::now_ms() - 1.0, next: 0.0, before: None });
        poll(&mut a, &egui::Context::default());
        assert!(a.screen_clip.is_none());
        assert!(a.status_msg.is_some());
    }
}
