//! Conversion of the page objects into a snapshot: the walk over modules, classes and functions,
//! and the names, types, visibility and inherited members each symbol carries. The objects come
//! from the HTML reader only, so every field is text or a kind the page names.

mod attribute;
mod class;
mod deprecation;
mod ext;
mod function;
mod inherit;
mod member_cx;
mod module;
mod name;
mod names;
mod resolve;
mod signature;
mod symbol;
mod type_ref;

use crate::languages::python::html::Object;
use crate::model::*;
use std::collections::BTreeMap;

/// The state of one conversion: the analysed modules, every object by its dotted path, and the
/// symbols emitted so far.
pub(super) struct Ctx<'a> {
    pub(super) roots: Vec<String>,
    pub(super) index: BTreeMap<String, &'a Object>,
    pub(super) out: Vec<Symbol>,
}

/// The snapshot of the module objects. Every symbol records the fields the pages do not carry
/// (`missing`) under `ext.htmlMissing`.
pub(in crate::languages::python) fn snapshot(
    roots: &BTreeMap<String, Object>,
    tool: &str,
    missing: &[&str],
) -> Snapshot {
    let mut cx = Ctx {
        roots: roots.keys().cloned().collect(),
        index: BTreeMap::new(),
        out: Vec::new(),
    };
    for (name, node) in roots {
        cx.index_object(name, node);
    }
    for (name, node) in roots {
        cx.emit_module(name, node, None, true);
    }
    let mut symbols = cx.out;
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    symbols.dedup_by(|a, b| a.id == b.id);
    ext::mark_missing(&mut symbols, missing);
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "python".into(),
        package: roots.keys().cloned().collect::<Vec<_>>().join(","),
        source: SourceInfo {
            tool: tool.into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: Vec::new(),
    }
}
