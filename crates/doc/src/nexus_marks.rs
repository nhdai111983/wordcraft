//! NexusOffice: Latin letters and their marks, for a search that can ignore diacritics or compare
//! them whichever way they are typed (`ế` as one character or as `e` with two marks). Built on the
//! collation's Unicode tables ([`crate::collate_ucd`]), so it covers the same letters.

use crate::collate_ucd::{canonical, ccc, letters};

/// Whether `c` is a combining mark of the letter before it.
pub fn is_mark(c: char) -> bool {
    ccc(c) != 0
}

/// Whether `text` has a letter with a diacritic, or a `đ`.
pub fn has_marks(text: &str) -> bool {
    text.chars().any(|c| matches!(c, 'đ' | 'Đ')) || canonical(text).chars().any(is_mark)
}

/// The characters that are the plain letter `base` with marks (`e` → `é ê ế …`; `d` → `ď … đ`),
/// of the same case.
pub fn marked_letters(base: char) -> impl Iterator<Item = char> {
    let stroke = match base {
        'd' => Some('đ'),
        'D' => Some('Đ'),
        _ => None,
    };
    let bare = !is_mark(base);
    letters().filter(move |(_, d)| bare && d.starts_with(base)).map(|(c, _)| c).chain(stroke)
}

/// Marks on one letter that [`spellings`] tries in every order; a longer run is not a letter of
/// any language it covers.
const MAX_MARKS: usize = 4;

/// Every way to write `cluster`, one letter with its marks, that is the same letter in Unicode:
/// composed, decomposed, partly composed, and with marks that don't interact in either order.
/// The longest marks run first, so that a search takes the whole letter.
pub fn spellings(cluster: &str) -> Vec<String> {
    let target = canonical(cluster);
    let mut out = vec![cluster.to_string()];
    let mut chars = target.chars();
    let Some(base) = chars.next() else { return out };
    let marks: Vec<char> = chars.collect();
    if marks.is_empty() || marks.len() > MAX_MARKS || !marks.iter().all(|m| is_mark(*m)) {
        return out;
    }
    let starts = std::iter::once((base, Vec::new()))
        .chain(letters().filter(|(_, d)| d.starts_with(base)).map(|(c, d)| (c, d.chars().skip(1).collect::<Vec<char>>())));
    for (start, taken) in starts {
        let mut rest = marks.clone();
        if !taken.iter().all(|m| rest.iter().position(|r| r == m).map(|i| rest.remove(i)).is_some()) {
            continue;
        }
        for order in orders(&rest) {
            let text: String = std::iter::once(start).chain(order).collect();
            if canonical(&text) == target && !out.contains(&text) {
                out.push(text);
            }
        }
    }
    out.sort_by_key(|t| std::cmp::Reverse(t.chars().count()));
    out
}

/// `marks` (at most [`MAX_MARKS`]) in every order.
fn orders(marks: &[char]) -> Vec<Vec<char>> {
    if marks.is_empty() {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for (i, first) in marks.iter().enumerate() {
        let others: Vec<char> = marks.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, m)| *m).collect();
        out.extend(orders(&others).into_iter().map(|o| std::iter::once(*first).chain(o).collect()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_is_found_however_it_is_typed() {
        // ậ: one character, two half-composed ways, and the marks in either order.
        let all = spellings("ậ");
        for way in ["ậ", "â\u{323}", "ạ\u{302}", "a\u{302}\u{323}", "a\u{323}\u{302}"] {
            assert!(all.iter().any(|w| w == way), "{way:?} in {all:?}");
            assert_eq!(spellings(way).len(), all.len(), "the same letter from {way:?}");
        }
        // Two marks above don't swap: ế is not an e with the acute under the circumflex.
        assert!(!spellings("ế").contains(&"e\u{301}\u{302}".to_string()));
        assert_eq!(spellings("e"), ["e"]);
        assert_eq!(spellings("đ"), ["đ"]);
        assert_eq!(spellings(""), [""]);
        let long = format!("a{}", "\u{301}".repeat(40));
        assert_eq!(spellings(&long), std::slice::from_ref(&long), "a hostile run is taken as it is");
    }

    #[test]
    fn marks_are_told_from_plain_letters() {
        for marked in ["Nguyễn", "u\u{31B}", "đi", "Đ", "é"] {
            assert!(has_marks(marked), "{marked}");
        }
        for plain in ["nguyen van uoc", "D 1.", "日本", ""] {
            assert!(!has_marks(plain), "{plain}");
        }
        let d: Vec<char> = marked_letters('d').collect();
        assert!(d.contains(&'đ') && !d.contains(&'Đ') && !d.contains(&'d'), "{d:?}");
        assert!(marked_letters('u').any(|c| c == 'ự') && marked_letters('1').next().is_none());
    }
}
