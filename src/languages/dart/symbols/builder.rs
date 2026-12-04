//! Builds the snapshot of one package: the package symbol, then every declaration with its members,
//! the top-level functions, accessors and variables, in the order the snapshot sorts by id.

use super::context::Context;
use super::ext::Ext;
use super::scope::mark_scoped_type_params;
use crate::languages::dart::package::Package;
use crate::model::{Kind, SCHEMA_VERSION, Snapshot, SourceInfo, Symbol, Unresolved, Visibility};

/// Builds the symbols of a package. `out` holds the symbols in build order, and `unresolved` the
/// notes the readers made.
pub(crate) struct Builder {
    pub(super) ctx: Context,
    pub(super) out: Vec<Symbol>,
    pub(super) unresolved: Vec<Unresolved>,
}

impl Builder {
    /// The snapshot of a package, with the notes the readers made about it.
    pub(crate) fn snapshot(pkg: &Package, notes: Vec<Unresolved>) -> Snapshot {
        let mut b = Self {
            ctx: Context::new(pkg),
            out: vec![],
            unresolved: notes,
        };
        let mut package = Symbol::new(pkg.prefix(), Kind::Package, &pkg.name);
        package.visibility = Visibility::Public;
        Ext::new(&mut package).package(&format!("lib/{}", pkg.entry_file), &pkg.referenced);
        b.out.push(package);
        b.sections(pkg);
        b.functions(pkg);
        b.accessors(pkg);
        b.variables(pkg);
        mark_scoped_type_params(&mut b.out);
        b.out.sort_by(|a, c| a.id.cmp(&c.id));
        b.unresolved
            .sort_by(|a, c| (&a.symbol, &a.reason).cmp(&(&c.symbol, &c.reason)));
        Snapshot {
            schema_version: SCHEMA_VERSION,
            language: "dart".into(),
            package: pkg.name.clone(),
            source: SourceInfo {
                tool: "dartdoc-html (dart doc output)".into(),
                tool_version: None,
                format_version: None,
            },
            symbols: b.out,
            unresolved: b.unresolved,
        }
    }
}
