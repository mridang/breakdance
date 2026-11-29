//! Reads the `dart doc` pages of one package into the dump the JSON adapter reads, with the notes
//! for what the pages leave out.

use super::super::json::Obj;
use super::attach::attach_member_source;
use super::classify::classify;
use super::context::Cx;
use super::exports::exported_decls;
use super::libraries::{library_pages, package_name, register_libraries};
use super::notes::unlinked_notes;
use super::page::Page;
use super::pages::{collect_member_decls, read_pages};
use crate::model::Unresolved;
use anyhow::{Result, bail};
use scraper::Html;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Reads the pages of one package into the dump object and the notes for what it could not read.
/// The inputs are the library page and one page per declaration and member. Fails when the pages
/// name no package, or hold no library page.
pub(crate) fn dump(pages: &[&str]) -> Result<(Value, Vec<Unresolved>)> {
    if pages.is_empty() {
        bail!("no dart HTML pages given");
    }
    let docs: Vec<Html> = pages.iter().map(|p| Html::parse_document(p)).collect();
    let package = package_name(&docs)?;
    let kinds: Vec<Option<Page>> = docs.iter().map(classify).collect();
    let libraries = library_pages(&kinds, &package);
    let Some((lib_name, lib_dir, entry)) = libraries.first().cloned() else {
        bail!("no dartdoc library page (<library>/index.html) among the inputs");
    };
    let entry_file = entry.unwrap_or_else(|| format!("{lib_name}.dart"));
    let prefix = format!("package:{package}/{entry_file}");
    let mut notes = vec![];
    let mut cx = Cx {
        package: package.clone(),
        libs: BTreeMap::new(),
        refs: BTreeMap::new(),
        unlinked: BTreeSet::new(),
        tparams: BTreeSet::new(),
        member_decl: BTreeMap::new(),
        lib: lib_name.clone(),
        exported: exported_decls(&docs, &kinds, &lib_dir),
    };
    register_libraries(&mut cx, &libraries, &lib_name, &prefix, &mut notes);
    let mut root = Obj::new();
    root.insert("package".into(), json!(package));
    root.insert("entry".into(), json!(format!("lib/{entry_file}")));
    root.insert("exports".into(), json!([]));
    collect_member_decls(&kinds, &mut cx);
    let single = libraries.len() == 1;
    let member_src = read_pages(
        &docs, &kinds, &lib_name, &lib_dir, &prefix, single, &mut root, &mut cx, &mut notes,
    );
    attach_member_source(&mut root, &member_src, &lib_name);
    unlinked_notes(&mut root, &cx, &docs, &prefix, &mut notes);
    let referenced = referenced_types(&root, &cx, &prefix);
    root.insert("referencedTypes".into(), Value::Object(referenced));
    Ok((Value::Object(root), notes))
}

/// The libraries each referenced type name is declared in: the links the pages make, and the
/// classes and stubs the dump declares, which belong to this package's entry library.
fn referenced_types(root: &Obj, cx: &Cx, prefix: &str) -> Obj {
    let mut referenced = Obj::new();
    for (n, libs) in &cx.refs {
        referenced.insert(n.clone(), json!(libs));
    }
    for n in ["classes", "hidden"] {
        for d in root.get(n).and_then(Value::as_array).into_iter().flatten() {
            if let Some(name) = d.get("name").and_then(Value::as_str) {
                referenced
                    .entry(name.to_string())
                    .or_insert(json!([prefix]));
            }
        }
    }
    referenced
}
