//! The notes a `dart doc` read leaves behind: names the pages use without a link. A library-private
//! name becomes a stub, since it is not documented; any other name is noted as unlinked.

use super::context::Context;
use super::doc::Doc;
use crate::base::html::Entry;
use crate::languages::dart::package::{Package, Sig, Stub};
use crate::model::Unresolved;
use std::collections::BTreeSet;

/// Names the pages do not link: keywords and builtins that need no note.
const SKIP: &[&str] = &[
    "Function",
    "required",
    "covariant",
    "late",
    "final",
    "const",
    "extends",
    "super",
    "this",
    "new",
    "static",
    "get",
    "set",
    "operator",
    "external",
    "factory",
    "abstract",
];

impl Context {
    /// Notes the names the pages leave unlinked: a private one becomes a stub of the package, and
    /// any other is noted as having no link, so that its origin stays unknown.
    pub(super) fn unlinked_notes(
        &self,
        pkg: &mut Package,
        docs: &[Doc<'_>],
        prefix: &str,
        notes: &mut Vec<Unresolved>,
    ) {
        let declared: BTreeSet<String> = declarations(pkg)
            .map(|e: &Entry<Sig>| e.name.clone())
            .collect();
        let mut tparams = self.tparams.clone();
        tparams.extend(docs.iter().flat_map(|d| d.type_parameter_names()));
        let mut note_names = vec![];
        for n in &self.unlinked {
            if declared.contains(n)
                || self.refs.contains_key(n)
                || crate::languages::dart::builtins::BUILTINS.contains(&n.as_str())
                || SKIP.contains(&n.as_str())
                || tparams.contains(n)
            {
                continue;
            }
            if n.starts_with('_') {
                pkg.hidden.push(Stub {
                    name: n.clone(),
                    declared_in: prefix.to_string(),
                });
                notes.push(Unresolved {
                    symbol: Some(format!("{prefix}#{n}")),
                    reason: concat!(
                        "library-private type named by the public API; ",
                        "not documented, so only a stub"
                    )
                    .into(),
                });
            } else {
                note_names.push(n.clone());
            }
        }
        for n in note_names {
            notes.push(Unresolved {
                symbol: None,
                reason: format!(
                    "type `{n}` has no link in the docs: unexported in this package or a \
                    dependency; origin unknown"
                ),
            });
        }
    }
}

/// The declarations of the package that a type name can name.
fn declarations(pkg: &Package) -> impl Iterator<Item = &Entry<Sig>> {
    [
        &pkg.classes,
        &pkg.mixins,
        &pkg.enums,
        &pkg.extensions,
        &pkg.extension_types,
        &pkg.typedefs,
    ]
    .into_iter()
    .flatten()
}
