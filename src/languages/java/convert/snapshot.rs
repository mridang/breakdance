//! Builds one snapshot from the class records of a dump, whichever input they were read from.

use super::context::Ctx;
use super::package::common_package;
use super::type_decl::adapt_type;
use crate::languages::java::dump::JType;
use crate::model::{SCHEMA_VERSION, Snapshot, SourceInfo};
use anyhow::Result;

/// Builds the snapshot from the class records, whichever input they were read from.
pub(crate) fn adapt_types(types: &[JType], source: SourceInfo) -> Result<Snapshot> {
    let root = Ctx {
        types: types.iter().map(|t| t.qualified_name.clone()).collect(),
        package: common_package(types),
        decl: types
            .iter()
            .map(|t| {
                let vars = t.type_parameters.iter().map(|p| p.name.clone()).collect();
                (t.qualified_name.clone(), vars)
            })
            .collect(),
        vars: vec![],
    };
    let mut symbols = Vec::new();
    let mut unresolved = Vec::new();
    for t in types {
        adapt_type(t, &root, &mut symbols, &mut unresolved);
    }
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "java".into(),
        package: root.package,
        source,
        symbols,
        unresolved,
    })
}
