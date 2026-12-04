//! Swift type text read into type references. The pages carry no USRs, so a name resolves only to
//! a generic parameter in scope; `Any` and `AnyObject` and the `[T]` and `[K : V]` forms are
//! builtin, and every other name is unknown.

use crate::base::convert::{Names, Scope, TypeSyntax};
use crate::base::html::{Brackets, collapse_whitespace};
use crate::model::{Origin, TypeRef};

/// Reads type text against the generic parameters in reach of a declaration.
pub(crate) struct Types {
    /// The generic parameters of the declaration and of its enclosing types.
    scope: Scope,
    /// The names the syntax resolves against: none, since the pages give no USRs.
    names: Names,
}

impl Types {
    /// Round, square, curly and angle brackets, where only `->` is an arrow (so the `>` of `<=>`
    /// closes) and quotes are plain text.
    pub(crate) const BRACKETS: Brackets = Brackets {
        pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')],
        quotes: &[],
        arrows: &["->"],
    };

    /// Swift's generic syntax: `Name<A, B>`, with every name resolved by [`Types::origin`] and
    /// every argument read by [`Types::read`].
    const SYNTAX: TypeSyntax = TypeSyntax::new(".")
        .with_arrows(&["->"])
        .with_origin(Self::origin)
        .with_argument(Self::argument);

    /// The type reader of a declaration whose generic parameters in reach are `params`.
    pub(crate) fn new(params: &[&str]) -> Self {
        Self {
            scope: Scope::of_names(params),
            names: Names::new(""),
        }
    }

    /// The reference of a type text as written.
    pub(crate) fn parse(&self, text: &str) -> TypeRef {
        Self::read(text, &self.scope, &self.names)
    }

    /// The reference of a type text: a `?` or `!` suffix and `Optional<T>` are nullable, `[T]`
    /// and `[K : V]` are builtin containers of their parts, and anything else is a name with its
    /// generic arguments.
    fn read(text: &str, scope: &Scope, names: &Names) -> TypeRef {
        let text = collapse_whitespace(text);
        let marked = text.strip_suffix(['?', '!']).map(str::trim);
        let core = marked.unwrap_or(&text);
        let body = match core.strip_prefix('[').and_then(|c| c.strip_suffix(']')) {
            Some(inner) => {
                let parts = match Self::BRACKETS.find_top(inner, " : ") {
                    Some(at) => vec![&inner[..at], &inner[at + 3..]],
                    None => vec![inner],
                };
                TypeRef {
                    origin: Origin::Builtin,
                    args: parts.iter().map(|p| Self::read(p, scope, names)).collect(),
                    ..TypeRef::text("")
                }
            }
            None => Self::SYNTAX.parse(core, scope, names),
        };
        let optional = core.starts_with("Optional<") && core.ends_with('>');
        TypeRef {
            nullable: Some(marked.is_some() || optional),
            text,
            ..body
        }
    }

    /// One generic argument, read like any type text.
    fn argument(_: &TypeSyntax, arg: &str, scope: &Scope, names: &Names) -> TypeRef {
        Self::read(arg, scope, names)
    }

    /// The origin of a base name, without `any`, `some` or `inout`: a type parameter in scope, a
    /// builtin for `Any` and `AnyObject`, and unknown otherwise.
    fn origin(base: &str, scope: &Scope, _: &Names) -> Option<(Origin, Option<String>)> {
        let name = ["any ", "some ", "inout "]
            .iter()
            .fold(base, |name, word| name.trim_start_matches(word))
            .trim();
        let origin = match name {
            _ if !name.is_empty() && scope.contains(name) => Origin::TypeParam,
            "Any" | "AnyObject" => Origin::Builtin,
            _ => Origin::Unknown,
        };
        Some((origin, None))
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "types.test.rs"]
mod tests;
