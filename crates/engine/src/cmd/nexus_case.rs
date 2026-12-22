//! NexusOffice: letter case that follows the text it goes into. Replace without Match case keeps a
//! sentence's capital ("Cửa hàng" → "Chi nhánh").

use super::find_pattern::{Opts, Piece};
use super::tools::upper_char;

/// How the letters of a match are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    /// Every letter, and at least two of them, is a capital.
    AllCaps,
    /// The first letter is a capital.
    FirstCapital,
    /// Anything else.
    AsTyped,
}

/// Combining marks are no letters, so a decomposed "Ấ" counts as its base letter.
fn style_of(found: &str) -> Style {
    let mut letters = found.chars().filter(|c| c.is_alphabetic());
    let Some(first) = letters.next() else { return Style::AsTyped };
    if !first.is_uppercase() {
        return Style::AsTyped;
    }
    let mut rest = letters.peekable();
    if rest.peek().is_some() && rest.all(char::is_uppercase) { Style::AllCaps } else { Style::FirstCapital }
}

/// Whether Replace with follows the case of each match: a plain search without Match case, and a
/// replacement typed in small letters. Capitals, wildcards or a regex mean "exactly as typed".
pub(crate) fn follows_match(pieces: &[Piece], o: &Opts) -> bool {
    let typed = || pieces.iter().filter_map(|p| if let Piece::Lit(t) = p { Some(t.chars()) } else { None }).flatten();
    !o.match_case && !o.wildcards && !o.regex && typed().any(char::is_lowercase) && !typed().any(char::is_uppercase)
}

/// `pieces` in the case of the match `found`. Only the typed text changes: what `^&` and `^c` put
/// in stays as it is, and so do the breaks and tabs of `^p` and `^t`.
pub(crate) fn in_case_of(pieces: &[Piece], found: &str, turkic: bool) -> Vec<Piece> {
    let mut out = pieces.to_vec();
    match style_of(found) {
        Style::AsTyped => {}
        Style::AllCaps => {
            for p in &mut out {
                if let Piece::Lit(t) = p {
                    *t = t.chars().map(|c| upper_char(c, turkic)).collect();
                }
            }
        }
        Style::FirstCapital => {
            // The first letter, unless text that isn't typed here comes before it.
            for p in &mut out {
                let Piece::Lit(t) = p else { break };
                let Some((at, c)) = t.char_indices().find(|(_, c)| c.is_alphabetic()) else { continue };
                t.replace_range(at..at + c.len_utf8(), &upper_char(c, turkic));
                break;
            }
        }
    }
    out
}
