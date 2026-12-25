//! NexusOffice: what kind of list a `.docx` says a list is (`w:multiLevelType`, ECMA-376 Part 1,
//! 17.9.12).

use serde_json::json;
use wordcraft_doc::{Document, StoryRef};
use wordcraft_engine::Session;
use wordcraft_engine::io::{open_bytes, save_bytes};

fn types(docx: &[u8]) -> Vec<String> {
    let mut zip = craft_zip::Archive::open(docx, craft_zip::Limits { max_entries: 100, max_total_bytes: 1 << 24 }).unwrap();
    let xml = String::from_utf8(zip.read("word/numbering.xml", 1 << 24).unwrap().unwrap()).unwrap();
    xml.split("<w:multiLevelType w:val=\"").skip(1).map(|s| s.split('"').next().unwrap().to_string()).collect()
}

/// Three items, one a level down, in the list `command` makes.
fn listed(command: &str, params: serde_json::Value) -> Session {
    let mut s = Session::new(Document::from_text("one\ntwo\nthree"));
    s.run("select.all", &json!({})).unwrap();
    s.run(command, &params).unwrap();
    s
}

/// The label and indents each paragraph shows.
fn shown(doc: &Document) -> Vec<String> {
    let mut counters = wordcraft_doc::numbering::Counters::default();
    let paths = doc.para_paths(StoryRef::Body);
    let paras = paths.iter().filter_map(|p| doc.para(StoryRef::Body, p));
    paras
        .map(|p| {
            let label = p.props.numbering.and_then(|n| counters.next_label(&doc.numbering, n.num, n.level));
            format!("{:?} {}", label.map(|(text, l)| (text, l.indent, l.hanging)), p.plain_text())
        })
        .collect()
}

#[test]
fn bullets_and_numbers_are_simple_lists_and_multilevel_ones_are_not() {
    let simple = [
        ("para.bullets", json!({})),
        ("para.bullets", json!({"kind": "–"})),
        ("para.numbering", json!({})),
        ("para.numbering", json!({"kind": "lowerLetter"})),
        ("para.defineBullet", json!({"char": "★"})),
        ("para.defineNumber", json!({"format": "upperRoman"})),
    ];
    let multilevel =
        [("para.multilevel", json!({})), ("para.multilevel", json!({"kind": "outline"})), ("list.multilevelPreset", json!({"preset": "headings"}))];
    let cases = simple.into_iter().map(|c| (c, "hybridMultilevel")).chain(multilevel.into_iter().map(|c| (c, "multilevel")));
    for ((command, params), want) in cases {
        let s = listed(command, params.clone());
        let saved = save_bytes("a.docx", &s.doc).unwrap();
        assert_eq!(types(&saved), [want], "{command} {params}");
        let again = open_bytes("a.docx", &saved).unwrap();
        assert_eq!(shown(&again), shown(&s.doc), "{command} {params}: it looks the same opened again");
        assert_eq!(types(&save_bytes("a.docx", &again).unwrap()), [want], "{command} {params}: and saved again");
    }
}

/// A list typed as "1. " is a simple one too.
#[test]
fn a_list_made_by_typing_is_a_simple_list() {
    let mut s = Session::new(Document::new());
    for c in ["1", ".", " ", "x"] {
        s.run("text.insert", &json!({"text": c})).unwrap();
    }
    assert_eq!(types(&save_bytes("a.docx", &s.doc).unwrap()), ["hybridMultilevel"]);
}

/// A list a file says is multilevel stays one, whatever its levels look like; and a simple list
/// redefined level by level becomes one.
#[test]
fn a_files_own_list_type_is_kept_until_the_list_is_redefined() {
    let s = listed("para.numbering", json!({}));
    let mut doc = s.doc.clone();
    std::sync::Arc::make_mut(&mut doc.numbering).abstracts[0].multi_level_type = None;
    let file = save_bytes("a.docx", &doc).unwrap();
    assert_eq!(types(&file), ["multilevel"]);
    let opened = open_bytes("a.docx", &file).unwrap();
    assert_eq!(types(&save_bytes("a.docx", &opened).unwrap()), ["multilevel"]);

    let mut s = s;
    let num = s.doc.numbering.nums[0].id;
    s.run("list.define", &json!({"num": num, "levels": [{}, {"text": "%1.%2."}]})).unwrap();
    assert_eq!(types(&save_bytes("a.docx", &s.doc).unwrap()), ["multilevel"]);
}
