//! NexusOffice: fields by what they are, not by their code. The code is in the dialog's "Field
//! code" line and in the row's tooltip.

use super::field::FIELDS;

/// Each field's name, the ones asked for most first.
const NAMES: &[(&str, &str)] = &[
    ("PAGE", "Page number"),
    ("NUMPAGES", "Number of pages"),
    ("DATE", "Today's date"),
    ("TIME", "Time now"),
    ("AUTHOR", "Author"),
    ("TITLE", "Title"),
    ("FILENAME", "File name"),
    ("SEQ", "Figure or table number"),
    ("CREATEDATE", "Date created"),
    ("SAVEDATE", "Date last saved"),
    ("PRINTDATE", "Date last printed"),
    ("SUBJECT", "Subject"),
    ("KEYWORDS", "Keywords"),
    ("COMMENTS", "Comments"),
    ("LASTSAVEDBY", "Last saved by"),
    ("REVNUM", "Times saved"),
    ("NUMWORDS", "Number of words"),
    ("NUMCHARS", "Number of characters"),
    ("SECTION", "Section number"),
    ("SECTIONPAGES", "Pages in this section"),
    ("REF", "Text of a bookmark"),
    ("PAGEREF", "Page of a bookmark"),
    ("STYLEREF", "Text of a style"),
    ("TOC", "Table of Contents"),
    ("MERGEFIELD", "Merge field"),
];

/// The field `code` in the interface's language; one without a name here is its code.
pub(super) fn label(code: &str) -> &str {
    NAMES.iter().find(|(known, _)| *known == code).map_or(code, |(_, name)| tl!(name))
}

/// The fields of `category` (`(All)` for each of them): code and description.
pub(super) fn in_category(category: &str) -> Vec<(&'static str, &'static str)> {
    let place = |code: &str| NAMES.iter().position(|(known, _)| *known == code).unwrap_or(NAMES.len());
    let mut fields: Vec<_> =
        FIELDS.iter().filter(|(_, of, _)| category == "(All)" || *of == category).map(|(code, _, about)| (*code, *about)).collect();
    fields.sort_by_key(|(code, _)| place(code));
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_field_has_a_name_in_the_list() {
        let listed = in_category("(All)");
        assert_eq!(listed.len(), FIELDS.len());
        for (code, _) in listed {
            assert!(NAMES.iter().any(|(known, _)| *known == code), "{code}");
        }
    }
}
