//! Reads the `dart doc` pages of one package into the dump the JSON adapter reads, with the notes
//! for what the pages leave out.

use super::super::json::Obj;
use super::assemble::{MemberSource, place};
use super::attach::attach_member_source;
use super::classify::classify;
use super::context::Cx;
use super::dialect::Dart;
use super::exports::exported_decls;
use super::libraries::{library_pages, package_name, register_libraries};
use super::notes::unlinked_notes;
use super::page::Page;
use super::pages::collect_member_decls;
use super::referenced::referenced_types;
use crate::base::html::{Page as Doc, Reader};
use crate::model::Unresolved;
use anyhow::{Result, bail};
use scraper::ElementRef;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// Reads the pages of one package into the dump object and the notes for what it could not read.
/// The inputs are the library page and one page per declaration and member. Fails when the pages
/// name no package, or hold no library page.
pub(crate) fn dump(pages: &[&str]) -> Result<(Value, Vec<Unresolved>)> {
    if pages.is_empty() {
        bail!("no dart HTML pages given");
    }
    let parsed: Vec<Doc> = pages.iter().map(|p| Doc::parse(p)).collect();
    let docs: Vec<ElementRef> = parsed.iter().map(Doc::root).collect();
    let package = package_name(&docs)?;
    let kinds: Vec<Option<Page>> = docs.iter().map(|d| classify(*d)).collect();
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
    let reader = Reader {
        dialect: Dart {
            cx: RefCell::new(cx),
            notes: RefCell::new(vec![]),
            lib_name: lib_name.clone(),
            lib_dir,
            prefix: prefix.clone(),
            single: libraries.len() == 1,
        },
    };
    let mut member_src = MemberSource::new();
    for page in &parsed {
        for e in reader.objects(page)? {
            place(&mut root, e, &mut member_src);
        }
    }
    let Dart {
        cx, notes: read, ..
    } = reader.dialect;
    let cx = cx.into_inner();
    notes.extend(read.into_inner());
    attach_member_source(&mut root, &member_src, &lib_name);
    unlinked_notes(&mut root, &cx, &docs, &prefix, &mut notes);
    let referenced = referenced_types(&root, &cx, &prefix);
    root.insert("referencedTypes".into(), Value::Object(referenced));
    Ok((Value::Object(root), notes))
}
