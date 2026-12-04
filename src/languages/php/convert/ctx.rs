//! The naming context of one parse: the classes it knows, the package root and where a type name
//! comes from.

use crate::languages::php::convert::names::*;
use crate::languages::php::convert::namespace::Namespace;
use crate::languages::php::convert::type_expr::TypeExpr;
use crate::languages::php::input::Class;
use crate::model::*;
use std::collections::BTreeMap;

/// The naming context of one parse: the known classes and the package root used to resolve type
/// names.
pub(crate) struct Ctx {
    /// lowercase fqcn -> canonical fqcn
    pub(crate) classes: BTreeMap<String, String>,
    pub(crate) package: String,
}

impl Ctx {
    /// The context of a set of classes: each class is known by its name, and the package is the
    /// longest namespace prefix the names share.
    pub(crate) fn new(classes: &[&Class]) -> Self {
        let names: Vec<&str> = classes.iter().map(|c| c.name.as_str()).collect();
        Self {
            classes: classes
                .iter()
                .map(|c| (c.name.to_ascii_lowercase(), c.name.clone()))
                .collect(),
            package: Namespace::common(&names),
        }
    }

    /// Parses a native or docblock type into a [`TypeRef`]. `fq` marks a name already fully
    /// qualified, `ns` is the namespace the type is written in, and `nullable` overrides the
    /// nullable flag read from the text.
    pub(crate) fn type_ref(
        &self,
        text: &str,
        fq: bool,
        ns: &str,
        nullable: Option<bool>,
    ) -> TypeRef {
        TypeExpr::new(self, fq, ns).resolve(text, nullable)
    }

    /// Where a type name comes from: a builtin, a class in the input, a name under the package,
    /// external, or unknown when a short name cannot be placed.
    pub(crate) fn origin(&self, name: &str, fq: bool, ns: &str) -> (Origin, Option<String>) {
        let bare = name.trim_start_matches('\\');
        let lower = bare.to_ascii_lowercase();
        if PSEUDO.contains(&lower.as_str()) {
            return (Origin::Builtin, None);
        }
        let global = fq || name.starts_with('\\');
        let candidates: Vec<String> = if global || ns.is_empty() {
            vec![bare.to_string()]
        } else {
            vec![format!("{ns}\\{bare}"), bare.to_string()]
        };
        for c in &candidates {
            if let Some(t) = self.classes.get(&c.to_ascii_lowercase()) {
                return (Origin::Internal, Some(t.clone()));
            }
        }
        if STDLIB.iter().any(|s| s.eq_ignore_ascii_case(bare)) && (global || !bare.contains('\\')) {
            return (Origin::Builtin, None);
        }
        if !bare.contains('\\') {
            return if global {
                (Origin::Builtin, None)
            } else {
                (Origin::Unknown, None)
            };
        }
        if !self.package.is_empty() && bare.starts_with(&format!("{}\\", self.package)) {
            return (Origin::Internal, None);
        }
        (Origin::External, None)
    }
}
