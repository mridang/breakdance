//! Rust type text read into type references. A type's head resolves through the links of the page
//! it is written on, the generic parameters in scope, `Self` and the primitive names; its type
//! arguments are read the same way.

use super::decl::{Generic, Text};
use crate::base::convert::Scope;
use crate::base::html::collapse_whitespace;
use crate::model::{Origin, TypeRef};
use std::collections::BTreeMap;

/// Reads the types written on one page, in the scope of one declaration.
#[derive(Clone)]
pub(crate) struct Types<'a> {
    /// The crate the page belongs to.
    krate: &'a str,
    /// The page's links: the text each shows, with the path its title names.
    links: &'a BTreeMap<String, String>,
    /// The generic parameters in scope.
    params: Scope,
    /// The id of the type `Self` names.
    owner: Option<String>,
}

impl<'a> Types<'a> {
    /// The crates whose items are the standard library's.
    const STD: &'static [&'static str] = &["std", "core", "alloc", "proc_macro", "test"];

    /// The primitive names, which resolve without a link.
    const PRIMITIVES: &'static [&'static str] = &[
        "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8",
        "u16", "u32", "u64", "u128", "usize", "never",
    ];

    /// The types of a page of `krate` with the given links, with nothing in scope.
    pub(crate) fn new(krate: &'a str, links: &'a BTreeMap<String, String>) -> Self {
        Self {
            krate,
            links,
            params: Scope::default(),
            owner: None,
        }
    }

    /// The crate the page belongs to.
    pub(crate) fn krate(&self) -> &'a str {
        self.krate
    }

    /// These types with the generic parameters added to the scope.
    pub(crate) fn with(&self, generics: &[Generic]) -> Self {
        let names: Vec<&str> = generics.iter().map(|g| g.name.as_str()).collect();
        Self {
            params: self.params.clone().with_type_params(&names),
            ..self.clone()
        }
    }

    /// These types with `Self` naming the type `id`.
    pub(crate) fn with_self(&self, id: &str) -> Self {
        Self {
            owner: Some(id.to_string()),
            ..self.clone()
        }
    }

    /// The reference of a type text: its head's origin and target, and its arguments in turn.
    pub(crate) fn parse(&self, text: &str) -> TypeRef {
        let text = collapse_whitespace(text);
        let (origin, target) = self.origin(&text);
        let args = Text(&text).args().iter().map(|a| self.parse(a)).collect();
        TypeRef {
            text,
            origin,
            target,
            args,
            nullable: None,
        }
    }

    /// The origin and target of a type's head. A tuple, array, never or function pointer is
    /// builtin; a path resolves by its crate; a bare name is a parameter in scope, a primitive,
    /// or what the page links it to.
    fn origin(&self, text: &str) -> (Origin, Option<String>) {
        let head = Text(text).unqualified();
        let name = Text(head).ident(true);
        if head.starts_with(['(', '[', '!']) || head.starts_with("fn(") || head.starts_with("fn ") {
            (Origin::Builtin, None)
        } else if name.is_empty() {
            (Origin::Unknown, None)
        } else if name == "Self" {
            (Origin::Internal, self.owner.clone())
        } else if name.contains("::") {
            self.located(name)
        } else if self.params.contains(name) {
            (Origin::TypeParam, None)
        } else if Self::PRIMITIVES.contains(&name) {
            (Origin::Builtin, None)
        } else {
            self.links
                .get(name)
                .map_or((Origin::Unknown, None), |path| self.located(path))
        }
    }

    /// The origin of a path, which is its own target: the analysed crate's, the standard
    /// library's, or another crate's.
    pub(crate) fn located(&self, path: &str) -> (Origin, Option<String>) {
        let first = path.split("::").next().unwrap_or(path);
        let origin = if first == self.krate {
            Origin::Internal
        } else if Self::STD.contains(&first) {
            Origin::Builtin
        } else {
            Origin::External
        };
        (origin, Some(path.to_string()))
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "types.test.rs"]
mod tests;
