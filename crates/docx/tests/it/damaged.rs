//! NexusOffice: damaged packages. Every file is built here, then broken.

use std::sync::Arc;

use proptest::prelude::*;
use wordcraft_doc::numbering::ListKind;
use wordcraft_doc::props::{CharProps, NumRef};
use wordcraft_doc::{Block, Document, Paragraph, StoryRef};
use wordcraft_docx::repair::{Loss, LossKind, read_checked, repair};
use wordcraft_docx::{read, write};

const W_NS: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const MAIN: &str = "word/document.xml";

type Parts = Vec<(String, Vec<u8>)>;

fn zip(parts: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut w = craft_zip::Writer::new();
    for (name, data) in parts {
        w.add(name, data, craft_zip::Compression::Deflated).unwrap();
    }
    w.finish().unwrap()
}

/// A list and many lines of text, as this app writes them.
fn sound() -> Vec<u8> {
    let mut d = Document::new();
    let num = Arc::make_mut(&mut d.numbering).add_list(ListKind::Numbered);
    d.body = (0..400)
        .map(|i| {
            let mut p = Paragraph::with_text(&format!("Line {i} says {}", i * 7919), CharProps::default());
            p.props.numbering = (i < 3).then_some(NumRef { num, level: 0 });
            Arc::new(Block::Para(p))
        })
        .collect();
    write(&d).unwrap()
}

fn parts_of(package: &[u8]) -> Parts {
    let mut z = craft_zip::Archive::open(package, craft_zip::Limits { max_entries: 1000, max_total_bytes: 1 << 24 }).unwrap();
    let names: Vec<String> = z.names().map(|n| n.into_owned()).collect();
    names.into_iter().map(|n| (n.clone(), z.read(&n, 1 << 24).unwrap().unwrap())).collect()
}

fn text(d: &Document) -> String {
    d.plain_text(StoryRef::Body)
}

/// What a file that opens lost without a word.
fn damage(bytes: &[u8]) -> Vec<Loss> {
    read_checked(bytes, &Default::default()).unwrap().1
}

fn fixed(bytes: &[u8]) -> Option<(Document, Vec<Loss>)> {
    repair(bytes, &Default::default())
}

fn kind_of(lost: &[Loss], part: &str) -> Option<LossKind> {
    lost.iter().find(|l| l.part == part).map(|l| l.kind)
}

/// Where the data of entry `name` starts and ends in `package`.
fn data_of(package: &[u8], name: &str) -> std::ops::Range<usize> {
    let find = |needle: &[u8], from: usize| package[from..].windows(needle.len()).position(|w| w == needle).unwrap() + from;
    let start = find(name.as_bytes(), 0) + name.len();
    start..find(b"PK", start)
}

fn body(xml: &str) -> Parts {
    let root = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="a" Type="{REL}/officeDocument" Target="{MAIN}"/></Relationships>"#
    );
    vec![("_rels/.rels".into(), root.into()), (MAIN.into(), format!("<w:document {W_NS}><w:body>{xml}</w:body></w:document>").into())]
}

fn para(text: &str) -> String {
    format!("<w:p><w:r><w:t>{text}</w:t></w:r></w:p>")
}

#[test]
fn a_sound_file_is_not_damaged() {
    assert_eq!(damage(&sound()), []);
    assert_eq!(damage(&zip(&body(&para("bare")))), []);
}

/// Cut in the middle of the text: the lines before the cut are there, in order and whole.
#[test]
fn a_file_cut_short_keeps_the_text_before_the_cut() {
    let good = sound();
    let main = data_of(&good, MAIN);
    let cut = &good[..main.start + main.len() / 2];
    assert!(read(cut).is_err());
    let (d, lost) = fixed(cut).unwrap();
    let (all, kept) = (text(&read(&good).unwrap()), text(&d));
    let whole: Vec<&str> = kept.lines().collect();
    assert!(whole.len() > 50 && all.lines().zip(&whole[..whole.len() - 1]).all(|(a, b)| a == *b), "{kept}");
    assert_eq!(kind_of(&lost, MAIN), Some(LossKind::Partial));
}

/// Only the zip's directory is gone: nothing is lost.
#[test]
fn a_file_without_its_directory_opens_whole() {
    let good = sound();
    let end = good.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
    assert!(read(&good[..end]).is_err());
    let (d, lost) = fixed(&good[..end]).unwrap();
    assert_eq!((text(&d), lost), (text(&read(&good).unwrap()), vec![]));
}

/// A part that fails its checksum is left out by the reader without a word: it is found, and what
/// can be read of it is kept.
#[test]
fn an_entry_that_fails_its_checksum_is_found() {
    let mut bad = sound();
    let at = data_of(&bad, "word/styles.xml");
    let middle = at.start + at.len() / 2;
    bad[middle] ^= 0xff;
    assert!(read(&bad).is_ok(), "the text is whole");
    assert_eq!(kind_of(&damage(&bad), "word/styles.xml"), Some(LossKind::Unreadable));
    let (d, lost) = fixed(&bad).unwrap();
    assert_eq!(text(&d), text(&read(&sound()).unwrap()));
    assert!(kind_of(&lost, "word/styles.xml").is_some(), "{lost:?}");
}

/// Text after a break in the XML is read too, each paragraph in its place.
#[test]
fn text_after_broken_xml_is_kept() {
    let (a, b) = (para("before"), para("after"));
    let cases = [
        ("a stray less-than sign", "<w:p><w:r><w:t>x <- y</w:t></w:r></w:p>", "before\nx <- y\nafter"),
        ("a lost end of paragraph", "<w:p><w:r><w:t>mid</w:t></w:r>", "before\nmid\nafter"),
        ("a damaged end tag", "<w:p><w:r><w:t>mid</w:#></w:r></w:p>", "before\nmid"),
        ("crossed end tags", "<w:p><w:r><w:t>mid</w:t></w:p></w:r>", "before\nmid\nafter"),
        ("a lost quote", r#"<w:p w:rsidR="1><w:r><w:t>mid</w:t></w:r></w:p>"#, "before\nmid\nafter"),
        ("an attribute twice", r#"<w:p w:rsidR="1" w:rsidR="2"><w:r><w:t>mid</w:t></w:r></w:p>"#, "before\nmid\nafter"),
    ];
    for (what, xml, want) in cases {
        let z = zip(&body(&format!("{a}{xml}{b}")));
        assert!(read(&z).is_err(), "{what}: the reader refuses it");
        let (d, lost) = fixed(&z).unwrap();
        assert!(text(&d).starts_with(want) && text(&d).contains("after"), "{what}: {:?}", text(&d));
        assert_eq!(kind_of(&lost, MAIN), Some(LossKind::Partial), "{what}");
    }
}

/// A table whose rows lost end tags doesn't swallow the text behind it.
#[test]
fn a_broken_table_ends_where_the_text_goes_on() {
    let cell = |t: &str| format!("<w:tc>{}", para(t));
    let xml = format!("<w:tbl><w:tr>{}{}</w:tr><w:tr>{}</w:tc></w:tr>{}", cell("a"), cell("b"), cell("c"), para("behind"));
    let (d, _) = fixed(&zip(&body(&xml))).unwrap();
    let Block::Table(t) = &*d.body[0] else { panic!("a table first: {:?}", d.body) };
    assert_eq!(t.rows.iter().map(|r| r.cells.len()).collect::<Vec<_>>(), [2, 1]);
    assert!(matches!(&*d.body[1], Block::Para(p) if p.plain_text() == "behind"));
}

/// Parts that are gone: the text opens and each missing part is named.
#[test]
fn missing_parts_are_named() {
    let without = |gone: &[&str]| {
        let mut parts = parts_of(&sound());
        parts.retain(|(n, _)| !gone.contains(&n.as_str()));
        zip(&parts)
    };
    let all = text(&read(&sound()).unwrap());
    for gone in ["word/styles.xml", "word/numbering.xml"] {
        let z = without(&[gone]);
        assert_eq!(damage(&z), [Loss { part: gone.into(), kind: LossKind::Missing }]);
        assert_eq!(text(&fixed(&z).unwrap().0), all);
    }
    // Without any relationships the text and the parts with usual names are found again.
    let (d, lost) = fixed(&without(&["_rels/.rels", "word/_rels/document.xml.rels", "[Content_Types].xml"])).unwrap();
    assert_eq!(text(&d), all);
    assert_eq!(d.numbering, read(&sound()).unwrap().numbering);
    assert_eq!(kind_of(&lost, "word/_rels/document.xml.rels"), Some(LossKind::Missing));
}

/// A damaged picture goes; the text and the sound picture stay.
#[test]
fn a_damaged_picture_is_left_out_and_named() {
    let pic = |id: &str| {
        format!(
            r#"<w:p><w:r><w:drawing><wp:inline xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"><wp:extent cx="914400" cy="914400"/><a:graphic xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:blipFill><a:blip r:embed="{id}"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"#
        )
    };
    let mut png = Vec::new();
    image::RgbaImage::from_fn(40, 40, |x, y| image::Rgba([x as u8 * 6, y as u8 * 6, (x * y) as u8, 255]))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let mut parts = body(&format!("{}{}{}", para("text"), pic("one"), pic("two")));
    let rels = ["one", "two"].map(|n| format!(r#"<Relationship Id="{n}" Type="{REL}/image" Target="media/{n}.png"/>"#)).concat();
    let rels = format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#);
    parts.push(("word/_rels/document.xml.rels".into(), rels.into()));
    parts.extend(["one", "two"].map(|n| (format!("word/media/{n}.png"), png.clone())));
    let mut z = zip(&parts);
    assert_eq!((damage(&z), read(&z).unwrap().media.len()), (vec![], 2));
    let at = data_of(&z, "word/media/one.png");
    let middle = at.start + at.len() / 2;
    z[middle] ^= 0xff;
    let (d, lost) = fixed(&z).unwrap();
    assert_eq!(lost, [Loss { part: "word/media/one.png".into(), kind: LossKind::Unreadable }]);
    assert!(text(&d).starts_with("text"));
    assert_eq!(d.media.len(), 1);
    assert_eq!(damage(&z), lost);
}

/// Nothing to read: no document, rather than an empty one.
#[test]
fn a_file_with_no_readable_text_stays_an_error() {
    assert!(fixed(b"").is_none());
    assert!(fixed(b"PK\x03\x04garbage").is_none());
    assert!(fixed(&zip(&body("<w:p/><w:p <w:"))).is_none());
    let good = sound();
    assert!(fixed(&good[..data_of(&good, MAIN).start]).is_none(), "cut before the text");
    assert!(fixed(&zip(&[("xl/workbook.xml".into(), b"<workbook><sheets/></workbook>".to_vec())])).is_none(), "another kind of file");
}

/// Hostile: what the reader refuses for its size or depth isn't let in as a damaged file, and
/// thousands of headers over the same data cost one pass.
#[test]
fn limits_hold_for_damaged_files() {
    let deep = format!("{}{}", "<w:sdt><w:sdtContent>".repeat(5_000), para("deep"));
    assert!(fixed(&zip(&body(&deep))).is_none());

    let mut many = Vec::new();
    for _ in 0..25_000 {
        many.extend_from_slice(b"PK\x03\x04\x14\0\0\0\x08\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\0\0\0x");
    }
    assert!(fixed(&many).is_none());

    // A bomb: 600 MB of zeros in entries whose sizes lie.
    let mut parts = body(&para("text"));
    parts.extend((0..3).map(|i| (format!("word/media/{i}.png"), vec![0u8; 200 << 20])));
    let bomb = zip(&parts);
    assert!(fixed(&bomb[..bomb.len() - 30]).is_none());
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..Default::default() })]

    /// Any cut and any changed bytes: a document or nothing, never a panic, and what is opened
    /// can be saved and read.
    #[test]
    fn broken_anywhere(cut in 0usize..=100, flips in prop::collection::vec((0usize..10_000, 1u8..), 0..6)) {
        let mut b = sound();
        b.truncate(b.len() * cut / 100);
        for (at, bits) in flips {
            let at = at * b.len() / 10_000;
            if let Some(x) = b.get_mut(at) {
                *x ^= bits;
            }
        }
        let _ = read_checked(&b, &Default::default());
        if let Some((d, _)) = fixed(&b) {
            prop_assert!(read(&write(&d).unwrap()).is_ok());
        }
    }
}
