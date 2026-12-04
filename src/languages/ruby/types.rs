//! Ruby type text read into type references. YARD types are first spelled as RBS; a name then
//! resolves against the namespaces the pages declare, searched from the owner outwards, and a name
//! that resolves to none is a literal, a builtin, or a name of the package or of another one.

use crate::base::convert::Names;
use crate::base::html::{Brackets, collapse_whitespace};
use crate::model::{Origin, TypeRef};
use std::collections::BTreeSet;

/// Reads type text against the ids the pages declare and the package root they share.
pub(crate) struct Types {
    /// The declared namespace ids, with the package root as the package.
    names: Names,
}

impl Types {
    /// Round, square and curly brackets, with no string literals, so a quote is plain text.
    pub(crate) const BRACKETS: Brackets = Brackets {
        pairs: &[('(', ')'), ('[', ']'), ('{', '}')],
        quotes: &[],
        arrows: &[],
    };

    /// Core and standard-library names, and the RBS keywords: a reference to one is builtin.
    const BUILTINS: &str = "String Integer Float Numeric Hash Array Symbol Proc Object \
        BasicObject Class Module Range Regexp Set Struct Time Date IO File Dir Exception \
        StandardError ArgumentError RuntimeError NilClass TrueClass FalseClass Comparable \
        Enumerable Enumerator Method Rational Complex Kernel Thread Mutex Fiber Random Encoding \
        StringIO URI Pathname Logger Tempfile Boolean bool void untyped nil self top bot any \
        boolish instance class true false singleton";

    /// The type reader of the declared ids. The package root is the first segment every id
    /// shares, when they all share one.
    pub(crate) fn new(ids: impl IntoIterator<Item = String>) -> Self {
        let declared: BTreeSet<String> = ids.into_iter().collect();
        let roots: BTreeSet<&str> = declared
            .iter()
            .filter_map(|id| id.split("::").next())
            .collect();
        let package = match roots.len() {
            1 => roots.first().copied().unwrap_or(""),
            _ => "",
        };
        Self {
            names: Names::new(package).with_declared(declared.iter().cloned()),
        }
    }

    /// The package root, empty when the ids share none.
    pub(crate) fn package(&self) -> &str {
        self.names.package()
    }

    /// A constant path without surrounding whitespace and a leading `::`.
    pub(crate) fn unrooted(name: &str) -> &str {
        name.trim().trim_start_matches("::")
    }

    /// The parts of a text split at each top-level `sep`, trimmed. A final part with no text is
    /// dropped; the others are kept even when empty.
    pub(crate) fn split(text: &str, sep: char) -> Vec<String> {
        let parts = Self::BRACKETS.split_trimmed(text, sep, true);
        match parts.split_last() {
            Some((last, rest)) if last.is_empty() => rest.to_vec(),
            _ => parts,
        }
    }

    /// YARD type notation in RBS spelling: angle and curly brackets become square ones, `=>`
    /// becomes a comma and `Boolean` becomes `bool`. Several types are joined as a union.
    pub(crate) fn rbs(types: &[String]) -> String {
        types
            .iter()
            .map(|t| {
                t.replace("=>", ",")
                    .replace(['<', '{'], "[")
                    .replace(['>', '}'], "]")
                    .replace("Boolean", "bool")
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }

    /// The reference of a type text written in the namespace `owner`. A union is read from its
    /// members, a `(...)` group is unwrapped, and `Name[...]` has its arguments read in turn.
    /// `nil` and a `?` suffix are nullable; `bool` and an unmarked constant are not.
    pub(crate) fn parse(&self, text: &str, owner: &str) -> TypeRef {
        let text = collapse_whitespace(text);
        let parts = Self::split(&text, '|');
        if parts.len() > 1 {
            return self.union(text, &parts, owner);
        }
        let marked = text.len() > 1 && text.ends_with('?') && !text.starts_with('^');
        let core = &text[..text.len() - usize::from(marked)];
        if core.starts_with('(') && Self::BRACKETS.matching_close(core, 0) == Some(core.len() - 1) {
            let inner = self.parse(&core[1..core.len() - 1], owner);
            return TypeRef {
                nullable: marked.then_some(true).or(inner.nullable),
                text,
                ..inner
            };
        }
        let (base, args) = match core.find('[') {
            Some(at) if at > 0 && core.ends_with(']') && !core.starts_with(['{', '^']) => (
                &core[..at],
                Self::split(&core[at + 1..core.len() - 1], ',')
                    .iter()
                    .map(|arg| self.parse(arg, owner))
                    .collect(),
            ),
            _ => (core, vec![]),
        };
        let constant = base.starts_with(|c: char| c.is_ascii_uppercase() || c == ':');
        let nullable = if base == "nil" || marked {
            Some(true)
        } else {
            (base == "bool" || (base != "Boolean" && constant)).then_some(false)
        };
        let (origin, target) = self.origin(base, owner);
        TypeRef {
            text,
            origin,
            target,
            args,
            nullable,
        }
    }

    /// The reference of a union: builtin when every member is, internal when one member is, and
    /// otherwise unknown. It is nullable when a member is.
    fn union(&self, text: String, parts: &[String], owner: &str) -> TypeRef {
        let members: Vec<TypeRef> = parts.iter().map(|p| self.parse(p, owner)).collect();
        let origins: Vec<Origin> = members
            .iter()
            .map(|t| t.origin)
            .filter(|o| *o != Origin::Builtin)
            .collect();
        TypeRef {
            origin: match origins.as_slice() {
                [] => Origin::Builtin,
                _ if origins.contains(&Origin::Internal) => Origin::Internal,
                _ => Origin::Unknown,
            },
            nullable: Some(members.iter().any(|t| t.nullable == Some(true))),
            ..TypeRef::text(text)
        }
    }

    /// The origin of a base name, and its target when the pages declare it. A literal is builtin;
    /// a declared name is internal; a core name is builtin; with a package root, an absolute name
    /// under another root is external and any other name is the package's own; without one, the
    /// name is unknown.
    fn origin(&self, base: &str, owner: &str) -> (Origin, Option<String>) {
        let base = base.trim();
        let name = Self::unrooted(base);
        let absolute = base.starts_with("::");
        let literal = (base.starts_with(':') && !absolute)
            || base.starts_with(['"', '\'', '^', '{', '[', '`', '-'])
            || base.starts_with(|c: char| c.is_ascii_digit());
        let declared = match base.strip_prefix("::") {
            Some(path) => self.names.is_declared(path).then(|| path.to_string()),
            None => self.names.resolve(base, owner, "::"),
        };
        if literal {
            (Origin::Builtin, None)
        } else if let Some(id) = declared {
            (Origin::Internal, Some(id))
        } else if name.starts_with('_') || Self::BUILTINS.split_whitespace().any(|b| b == name) {
            (Origin::Builtin, None)
        } else if self.package().is_empty() {
            (Origin::Unknown, None)
        } else if absolute && name.split("::").next() != Some(self.package()) {
            (Origin::External, None)
        } else {
            (Origin::Internal, None)
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "types.test.rs"]
mod tests;
