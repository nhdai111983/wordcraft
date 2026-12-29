//! NexusOffice: mail merge with a Vietnamese recipient list.
//!
//! The address block and the greeting line find a list's columns by their English names, so a
//! list headed "Họ tên", "Địa chỉ" gave an empty address and "Dear Sir or Madam". Here are the
//! Vietnamese names of those columns, with or without diacritics, in any case, and the order and
//! the greeting a Vietnamese letter has.

/// The address parts of `mailings.matchFields` and the Vietnamese column names that hold them,
/// folded ([`fold`]).
const COLUMNS: [(&str, &[&str]); 9] = [
    ("title", &["danhxung", "xungho", "ong/ba", "ongba"]),
    ("firstName", &["ten", "hoten", "hovaten", "hotendaydu", "tenkhachhang", "tennguoinhan", "nguoinhan", "khachhang"]),
    ("lastName", &["ho", "hodem", "holot", "hovatendem", "hotendem"]),
    ("company", &["congty", "tencongty", "donvi", "tendonvi", "coquan", "tencoquan"]),
    ("address", &["diachi", "diachi1", "diachilienhe", "diachinhan"]),
    ("city", &["thanhpho", "tinhthanh", "tinhthanhpho", "tinh/thanhpho", "tinh/tp"]),
    ("state", &["tinh"]),
    ("postal", &["mabuuchinh", "mabuudien"]),
    ("country", &["quocgia"]),
];

/// `header` in lower case without diacritics, spaces, `_` and `:`.
fn fold(header: &str) -> String {
    header
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !matches!(c, ' ' | '\u{a0}' | '_' | ':' | '\u{300}'..='\u{36f}'))
        .map(|c| match c {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ' | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => 'e',
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ' | 'ở' | 'ỡ' | 'ợ' => 'o',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => 'u',
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'đ' => 'd',
            c => c,
        })
        .collect()
}

/// The column of `headers` that holds the address part `part` under a Vietnamese name.
pub(crate) fn column(headers: &[String], part: &str) -> Option<String> {
    let (_, names) = COLUMNS.iter().find(|(p, _)| *p == part)?;
    headers.iter().find(|h| names.contains(&fold(h).as_str())).cloned()
}

/// Whether a person's name in this list is written the Vietnamese way, the family name first: its
/// name column has a Vietnamese heading.
pub(crate) fn names_are_vietnamese(headers: &[String]) -> bool {
    column(headers, "firstName").is_some() || column(headers, "lastName").is_some()
}

/// The greeting of a Vietnamese letter to `name` ("Ông Nguyễn Văn An"), or to nobody in particular.
pub(crate) fn greeting(name: &str) -> String {
    if name.is_empty() { "Kính gửi Quý khách,".into() } else { format!("Kính gửi {name},") }
}

#[cfg(test)]
mod tests {
    use crate::Session;
    use serde_json::json;
    use wordcraft_doc::{Document, StoryRef};

    /// The merged text of a letter with an address block and a greeting line for `csv`.
    fn letter(csv: &str) -> String {
        let mut s = Session::new(Document::new());
        s.run("mailings.recipients", &json!({"csv": csv})).unwrap();
        s.run("mailings.addressBlock", &json!({})).unwrap();
        s.run("text.newParagraph", &json!({})).unwrap();
        s.run("mailings.greetingLine", &json!({})).unwrap();
        s.run("mailings.finish", &json!({})).unwrap();
        s.doc.plain_text(StoryRef::Body)
    }

    #[test]
    fn a_vietnamese_list_fills_the_address_and_the_greeting() {
        let t = letter("Danh xưng,Họ,Tên,Địa chỉ,Thành phố\nÔng,Nguyễn Văn,An,12 Lê Lợi,Huế");
        for part in ["Ông Nguyễn Văn An", "12 Lê Lợi", "Huế", "Kính gửi Ông Nguyễn Văn An,"] {
            assert!(t.contains(part), "{part} in {t}");
        }
    }

    /// Lists come without diacritics, in capitals, and decomposed (from a Mac).
    #[test]
    fn a_heading_is_known_however_it_is_typed() {
        for heading in ["Họ và tên", "HỌ TÊN", "ho_ten", "Ho\u{323} te\u{302}n", "Tên khách hàng"] {
            let t = letter(&format!("{heading},Địa chỉ\nTrần Thị Bình,5 Hai Bà Trưng"));
            assert!(t.contains("Kính gửi Trần Thị Bình,") && t.contains("5 Hai Bà Trưng"), "{heading}: {t}");
        }
    }

    /// The letter's own language decides when nobody's name is known.
    #[test]
    fn a_vietnamese_letter_without_a_name_greets_the_customer() {
        let mut s = Session::new(Document::from_text("Trân trọng thông báo lịch nghỉ Tết của công ty chúng tôi.\n"));
        s.run("mailings.recipients", &json!({"csv": "Mã\nKH01"})).unwrap();
        s.run("mailings.greetingLine", &json!({})).unwrap();
        s.run("mailings.finish", &json!({})).unwrap();
        let t = s.doc.plain_text(StoryRef::Body);
        assert!(t.contains("Kính gửi Quý khách,"), "{t}");
    }

    #[test]
    fn an_english_list_keeps_its_order_and_greeting() {
        let t = letter("First Name,Last Name\nAda,Lovelace");
        assert!(t.contains("Dear Ada Lovelace,"), "{t}");
    }
}
