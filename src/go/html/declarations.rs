//! Turns page headings into types, functions, values and warnings for one package.

use super::dialect::GoSig;
use super::func::parse_func;
use super::types::parse_type;
use super::values::parse_values;
use crate::base::html::Entry;
use crate::go::dump::{FuncSpec, TypeSpec, ValueSpec};

/// The declarations read from one page, together with the warnings for anything that could not be
/// read.
#[derive(Default)]
pub struct Declared {
    pub types: Vec<TypeSpec>,
    pub funcs: Vec<FuncSpec>,
    pub values: Vec<ValueSpec>,
    pub warnings: Vec<String>,
}

/// Parses every heading into types, functions and values, then attaches methods to their receiver
/// types.
pub fn collect_declarations(objects: Vec<Entry<GoSig>>, path: &str, vis: &str) -> Declared {
    let mut declared = Declared::default();
    let mut methods: Vec<(String, FuncSpec)> = vec![];
    for object in objects {
        let Entry {
            kind,
            path: id,
            docs,
            sig,
            extra: tags,
            ..
        } = object;
        let docs = docs.unwrap_or_default();
        let GoSig { decl, extra, links } = sig;
        let Some(decl) = decl else {
            declared
                .warnings
                .push(format!("{id}: no declaration block"));
            continue;
        };
        let parsed = match kind {
            "value" => {
                declared
                    .values
                    .extend(parse_values(&decl, &docs, vis, path, &links));
                continue;
            }
            "function" => {
                parse_func(&decl, &docs, vis, path, &links).map(|f| declared.funcs.push(f))
            }
            "method" => parse_func(&decl, &docs, vis, path, &links).map(|f| {
                methods.push((id.split('.').next().unwrap_or("").to_string(), f));
            }),
            "type" => parse_type(&decl, &docs, vis, path, &links).map(|t| declared.types.push(t)),
            _ => {
                let other = tags.get("dataKind").and_then(|v| v.as_str()).unwrap_or("");
                declared
                    .warnings
                    .push(format!("{id}: unknown data-kind `{other}`"));
                continue;
            }
        };
        if parsed.is_none() {
            declared
                .warnings
                .push(format!("{id}: declaration not understood"));
        }
        for e in extra {
            declared
                .values
                .extend(parse_values(&e, "", vis, path, &links));
        }
    }
    attach_methods(&mut declared, methods);
    declared
}

fn attach_methods(declared: &mut Declared, methods: Vec<(String, FuncSpec)>) {
    for (owner, m) in methods {
        match declared.types.iter_mut().find(|t| t.name == owner) {
            Some(t) => t.methods.push(m),
            None => declared.warnings.push(format!(
                "method {}: receiver type {owner} not on page",
                m.name
            )),
        }
    }
}
