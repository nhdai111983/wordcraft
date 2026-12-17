//! NexusOffice (W1.3): the list of Vietnamese templates (`crate::nexus_templates_vi`), for the
//! Home gallery and the automation interface. `file.new {"template": id}` opens one.

use serde_json::{Value, json};

use crate::nexus_templates_vi::CATALOG;
use crate::{CmdResult, CommandSpec, Session};

pub const ID: &str = "file.templatesVi";

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new(ID, "Vietnamese Templates", "File › New", list)
            .params(r#"{} → {"templates": [{"id" (pass to file.new as "template"), "name", "group", "keywords" (without marks, for search)}]}: administrative documents laid out per Decree 30 and everyday forms, on A4 in Vietnamese"#)
            .pure(),
    ]
}

fn list(_: &mut Session, _: &Value) -> CmdResult {
    let templates: Vec<Value> = CATALOG.iter().map(|t| json!({"id": t.id, "name": t.name, "group": t.group, "keywords": t.keywords})).collect();
    Ok(json!({ "templates": templates }))
}
