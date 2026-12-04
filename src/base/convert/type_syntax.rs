//! The type-text rules of one language, and the parse of a type text into a
//! [`TypeRef`](crate::model::TypeRef) that those rules give.
//!
//! A language states its rules once as a constant, with [`TypeSyntax::new`] and the `with_*`
//! methods: the separator of qualified names, the generic brackets, the array suffix, the nullable
//! marker, and the builtin and standard-library names. [`TypeSyntax::parse`] then reads any type
//! text in that syntax: generic arguments, arrays, nullability, and the origin of each name, with
//! its target when the snapshot declares it.
//!
//! An array is read as a builtin container whose single argument is its element. The Java reader
//! gave an array the origin of its element instead; Java migrates to this rule.
//!
//! Migration, per language, replaces:
//! - `java/convert.rs`: `parse_type`, `parse_inner` and `origin_of`, with `split_top` and the
//!   `Names` lookup they use.
//! - `dotnet/convert.rs`: `Ctx::parse` and `Ctx::origin`; the CLR `` `N `` arity suffix stays in
//!   the language.
//! - `dart/types.rs`: `Names::type_ref`, `split_top` and the `TYPE_BRACKETS` constant.
//! - `php/types.rs`: `Ctx::origin`, `TypeExpr::parse` and `depth_parts`; the union split stays in
//!   the language and uses [`TypeSyntax::split_top`].
//! - `ruby/convert.rs`: `Ctx::ty`, `Ctx::split_args` and `Ctx::base_origin`; unions stay in the
//!   language.
//! - `python/convert.rs`: `Ctx::type_ref` and `Ctx::origin_of`; the language resolves a dotted
//!   module path before it calls `parse`.
//! - `go/convert.rs`: `type_ref`, `named_type` and `classify`; Go writes its array as a prefix,
//!   which the language handles before it calls `parse`.

use super::names::Names;
use super::scope::Scope;
use crate::base::html::{Brackets, collapse_whitespace};
use crate::model::{Origin, TypeRef};

/// The type-text rules of one language. Built from a constant with [`TypeSyntax::new`] and the
/// `with_*` methods, so each language's syntax reads as a single expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeSyntax {
    /// The separator between the parts of a qualified name, such as `.`, `::` or `\`.
    separator: &'static str,
    /// The character that opens a generic argument list.
    generic_open: char,
    /// The character that closes a generic argument list.
    generic_close: char,
    /// The suffix that makes a type an array of its element, such as `[]`; empty for none.
    array_suffix: &'static str,
    /// The marker written before a nullable type, such as `?` in PHP; `None` for none.
    nullable_prefix: Option<char>,
    /// The marker written after a nullable type, such as `?` in Dart; `None` for none.
    nullable_suffix: Option<char>,
    /// Whole names that are language builtins, such as `int` or `string`.
    builtins: &'static [&'static str],
    /// The first part of each qualified name that belongs to the standard library, such as `java`.
    stdlib: &'static [&'static str],
}

impl TypeSyntax {
    /// A syntax with the given qualified-name separator, angle-bracket generics, and no array,
    /// nullable marker, builtin or standard-library names. Add those with the `with_*` methods.
    pub const fn new(separator: &'static str) -> Self {
        Self {
            separator,
            generic_open: '<',
            generic_close: '>',
            array_suffix: "",
            nullable_prefix: None,
            nullable_suffix: None,
            builtins: &[],
            stdlib: &[],
        }
    }

    /// This syntax with other characters for the generic argument list, such as `[` and `]`.
    pub const fn with_generics(self, open: char, close: char) -> Self {
        Self {
            generic_open: open,
            generic_close: close,
            ..self
        }
    }

    /// This syntax with an array suffix, such as `[]`.
    pub const fn with_array(self, suffix: &'static str) -> Self {
        Self {
            array_suffix: suffix,
            ..self
        }
    }

    /// This syntax with a nullable marker written before the type, such as `?`.
    pub const fn with_nullable_prefix(self, marker: char) -> Self {
        Self {
            nullable_prefix: Some(marker),
            ..self
        }
    }

    /// This syntax with a nullable marker written after the type, such as `?`.
    pub const fn with_nullable_suffix(self, marker: char) -> Self {
        Self {
            nullable_suffix: Some(marker),
            ..self
        }
    }

    /// This syntax with the whole names the language treats as builtins.
    pub const fn with_builtins(self, names: &'static [&'static str]) -> Self {
        Self {
            builtins: names,
            ..self
        }
    }

    /// This syntax with the first parts of the qualified names that are standard library.
    pub const fn with_stdlib(self, roots: &'static [&'static str]) -> Self {
        Self {
            stdlib: roots,
            ..self
        }
    }

    /// The parts of a text split at each `sep` outside every bracket (`<>`, `()`, `[]` and `{}`),
    /// each trimmed. Empty parts are kept, so `a||b` has three parts.
    pub fn split_top<'a>(&self, text: &'a str, sep: char) -> Vec<&'a str> {
        Brackets {
            quotes: &[],
            ..Brackets::with_angles(false)
        }
        .split_top(text, sep)
        .into_iter()
        .map(str::trim)
        .collect()
    }

    /// Parses a type text as written into a type reference. The text is kept with its whitespace
    /// collapsed. Nullability is `Some(true)` when the text carries the nullable marker and `None`
    /// otherwise, since only the language knows that an unmarked type is not nullable.
    pub fn parse(&self, text: &str, scope: &Scope, names: &Names) -> TypeRef {
        let text = collapse_whitespace(text);
        let (core, nullable) = self.strip_nullable(&text);
        let reference = self.body(core, scope, names);
        TypeRef {
            text,
            nullable,
            ..reference
        }
    }

    /// The type reference of a type text without its nullable marker: an array of its element, or
    /// a name with its generic arguments and origin.
    fn body(&self, core: &str, scope: &Scope, names: &Names) -> TypeRef {
        match self.array_element(core) {
            Some(element) => TypeRef {
                origin: Origin::Builtin,
                args: vec![self.parse(element, scope, names)],
                ..TypeRef::text(core)
            },
            None => {
                let (base, args) = self.split_generic(core);
                let (origin, target) = self.origin(base, scope, names);
                TypeRef {
                    origin,
                    target,
                    args: args
                        .iter()
                        .map(|arg| self.parse(arg, scope, names))
                        .collect(),
                    ..TypeRef::text(core)
                }
            }
        }
    }

    /// The text with its nullable marker removed, and whether it carried one.
    fn strip_nullable<'a>(&self, text: &'a str) -> (&'a str, Option<bool>) {
        let stripped = self
            .nullable_prefix
            .and_then(|marker| text.strip_prefix(marker))
            .or_else(|| {
                self.nullable_suffix
                    .and_then(|marker| text.strip_suffix(marker))
                    .map(str::trim_end)
            });
        match stripped {
            Some(core) => (core.trim(), Some(true)),
            None => (text, None),
        }
    }

    /// The element of an array written with this syntax's suffix, or `None` when the text is not an
    /// array or the syntax has no array suffix.
    fn array_element<'a>(&self, core: &'a str) -> Option<&'a str> {
        if self.array_suffix.is_empty() {
            None
        } else {
            core.strip_suffix(self.array_suffix)
        }
    }

    /// The base name and the generic argument texts of a type text. A text with no generic list is
    /// its own base.
    fn split_generic<'a>(&self, core: &'a str) -> (&'a str, Vec<&'a str>) {
        match core.find(self.generic_open) {
            Some(open) if open > 0 && core.ends_with(self.generic_close) => {
                let after_open = &core[open + self.generic_open.len_utf8()..];
                let inner = &after_open[..after_open.len() - self.generic_close.len_utf8()];
                (&core[..open], self.split_top(inner, ','))
            }
            _ => (core, vec![]),
        }
    }

    /// The origin of a base name, and its target when the snapshot declares it. The rules are
    /// tried in order: a type parameter in scope, a type the snapshot declares, a builtin, a name
    /// of the analysed package that the snapshot does not list, a qualified name from a dependency,
    /// and otherwise an unknown bare name.
    fn origin(&self, base: &str, scope: &Scope, names: &Names) -> (Origin, Option<String>) {
        if scope.contains(base) {
            (Origin::TypeParam, None)
        } else if names.is_declared(base) {
            (Origin::Internal, Some(base.to_string()))
        } else if self.is_builtin(base) {
            (Origin::Builtin, None)
        } else if names.is_own(base, self.separator) {
            (Origin::Internal, None)
        } else if base.contains(self.separator) {
            (Origin::External, None)
        } else {
            (Origin::Unknown, None)
        }
    }

    /// Whether a base name is a builtin: a listed name, or a name under a standard-library root.
    fn is_builtin(&self, base: &str) -> bool {
        let root = base.split(self.separator).next().unwrap_or(base);
        self.builtins.iter().any(|name| *name == base)
            || self.stdlib.iter().any(|name| *name == root)
    }
}

#[cfg(test)]
#[path = "type_syntax.test.rs"]
mod tests;
