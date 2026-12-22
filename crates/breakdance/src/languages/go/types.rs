//! Go type text read into type references. A bare name is first qualified: a name the page links
//! to takes the link's target, a predeclared name or a type parameter stays as it is, and any
//! other name belongs to the page's package. The reference then takes its origin from the named
//! type: a type parameter, a predeclared type, the standard library, the module or another one.

use super::decl::Code;
use crate::base::convert::Names;
use crate::model::{Origin, TypeRef};
use std::collections::BTreeMap;

/// Reads the type text of one object's declarations.
pub(crate) struct Types<'a> {
    /// The module, and the ids of the types the pages declare.
    names: &'a Names,
    /// The import path of the package the text is written in.
    own: &'a str,
    /// The qualified name each link text of the object points at.
    links: &'a BTreeMap<String, String>,
}

impl<'a> Types<'a> {
    /// The predeclared identifiers, which a type uses unqualified.
    const PREDECLARED: &'static str = "bool byte comparable complex64 complex128 error float32 \
        float64 int int8 int16 int32 int64 rune string uint uint8 uint16 uint32 uint64 uintptr \
        any nil";

    /// The type reader of an object written in the package `own`, with its links.
    pub(crate) fn new(names: &'a Names, own: &'a str, links: &'a BTreeMap<String, String>) -> Self {
        Self { names, own, links }
    }

    /// True for a predeclared identifier.
    fn predeclared(name: &str) -> bool {
        Self::PREDECLARED.split(' ').any(|p| p == name)
    }

    /// The reference of a type text as written, with the type parameters in `scope`.
    pub(crate) fn read(&self, text: &str, scope: &[String]) -> TypeRef {
        let text = Code(text.trim()).without_func_names();
        self.reference(&self.qualify(&text, scope), scope)
    }

    /// The text with every bare name qualified, one name at a time. A name followed by `(` is a
    /// call or a method, not a type, so it stays as it is.
    fn qualify(&self, text: &str, scope: &[String]) -> String {
        let Some(first) = text.chars().next() else {
            return String::new();
        };
        let word = first.is_alphabetic() || first == '_';
        let end = match first {
            _ if word => text.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.')),
            _ if first.is_ascii_digit() => text.find(|c: char| !c.is_alphanumeric()),
            _ => text.find(|c: char| c.is_alphabetic() || c == '_' || c.is_ascii_digit()),
        };
        let (piece, rest) = text.split_at(end.unwrap_or(text.len()));
        let called = rest.trim_start().starts_with('(') && piece != "func";
        let piece = match word && !called {
            true => self.qualified(piece, scope),
            false => piece.to_string(),
        };
        piece + &self.qualify(rest, scope)
    }

    /// One name qualified: its link's target, the name itself when it is already qualified, a
    /// keyword, predeclared or a type parameter, and otherwise the name in the page's package.
    fn qualified(&self, name: &str, scope: &[String]) -> String {
        let keyword = matches!(name, "func" | "struct" | "interface" | "map" | "chan");
        match self.links.get(name) {
            Some(target) => target.clone(),
            None if name.contains('.') || keyword || Self::predeclared(name) => name.to_string(),
            None if scope.iter().any(|s| s == name) => name.to_string(),
            None => format!("{}.{name}", self.own),
        }
    }

    /// The reference of a qualified type text. Its origin and arguments are those of the type it
    /// names past its pointer, channel, slice, map and variadic prefixes; `untyped` kinds are
    /// builtin, and a pointer is nullable.
    pub(crate) fn reference(&self, text: &str, scope: &[String]) -> TypeRef {
        let text = text.trim();
        let plain = TypeRef {
            nullable: text.starts_with('*').then_some(true),
            ..TypeRef::text(text)
        };
        if text.starts_with("untyped ") {
            return TypeRef {
                origin: Origin::Builtin,
                ..plain
            };
        }
        let Some(head) = Self::head(text) else {
            return plain;
        };
        let end = head.find(|c: char| !(c.is_alphanumeric() || "_./-~".contains(c)));
        let (name, rest) = head.split_at(end.unwrap_or(head.len()));
        if name.is_empty() || matches!(name, "func" | "struct" | "interface") {
            return plain;
        }
        if scope.iter().any(|s| s == name) {
            return TypeRef {
                origin: Origin::TypeParam,
                ..plain
            };
        }
        let args = match rest.strip_prefix('[') {
            Some(inner) if Code(rest).close(0) == Some(rest.len() - 1) => {
                let args = Code(&inner[..inner.len() - 1]).split(',');
                args.iter().map(|arg| self.reference(arg, scope)).collect()
            }
            _ => vec![],
        };
        let (origin, target) = self.origin(name);
        TypeRef {
            origin,
            target,
            args,
            ..plain
        }
    }

    /// The type a reference names, past its pointer, channel, slice, map and variadic prefixes.
    fn head(text: &str) -> Option<&str> {
        let prefixes = ["*", "<-chan ", "chan<- ", "chan ", "...", "~"];
        if let Some(rest) = prefixes.iter().find_map(|p| text.strip_prefix(p)) {
            return Self::head(rest);
        }
        let open = match text {
            _ if text.starts_with("map[") => 3,
            _ if text.starts_with('[') => 0,
            _ => return Some(text),
        };
        Self::head(&text[Code(text).close(open)? + 1..])
    }

    /// Where a named type comes from: predeclared, the module (with its id when the pages
    /// declare it), another module, whose path starts with a domain, or the standard library.
    fn origin(&self, name: &str) -> (Origin, Option<String>) {
        let Some((path, _)) = name.rsplit_once('.') else {
            let builtin = Self::predeclared(name);
            return (
                if builtin {
                    Origin::Builtin
                } else {
                    Origin::Unknown
                },
                None,
            );
        };
        if self.names.is_own(path, "/") {
            let target = self.names.is_declared(name).then(|| name.to_string());
            return (Origin::Internal, target);
        }
        match path
            .split('/')
            .next()
            .is_some_and(|root| root.contains('.'))
        {
            true => (Origin::External, None),
            false => (Origin::Builtin, None),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "types.test.rs"]
mod tests;
