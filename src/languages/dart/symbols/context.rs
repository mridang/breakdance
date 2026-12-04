//! The name context of one package: the entry library's prefix, the ids of its declarations and the
//! libraries the referenced types come from.

use crate::languages::dart::package::Package;
use std::collections::BTreeMap;

/// What the builder knows about the names of the package.
pub(super) struct Context {
    /// The id prefix of the entry library, `package:<pkg>/<entry>`.
    pub(super) prefix: String,
    /// The package being built.
    pub(super) package: String,
    /// Declared name to the id it resolves to.
    pub(super) names: BTreeMap<String, String>,
    /// Every type the public API names, with the libraries that declare a type of that name.
    pub(super) libs: BTreeMap<String, Vec<String>>,
}

impl Context {
    /// The names of a package: each declaration's id, and each stub's id in the library declaring
    /// it.
    pub(super) fn new(pkg: &Package) -> Self {
        let prefix = pkg.prefix();
        let mut names: BTreeMap<String, String> = BTreeMap::new();
        let decls = [
            &pkg.classes,
            &pkg.mixins,
            &pkg.enums,
            &pkg.extensions,
            &pkg.extension_types,
            &pkg.typedefs,
        ];
        for e in decls.into_iter().flatten() {
            names
                .entry(e.name.clone())
                .or_insert(format!("{prefix}#{}", e.name));
        }
        for s in &pkg.hidden {
            names
                .entry(s.name.clone())
                .or_insert(format!("{}#{}", s.declared_in, s.name));
        }
        Self {
            prefix,
            package: pkg.name.clone(),
            names,
            libs: pkg.referenced.clone(),
        }
    }

    /// The id of a top-level declaration named `name` in the entry library.
    pub(super) fn top_id(&self, name: &str) -> String {
        format!("{}#{}", self.prefix, name)
    }
}
