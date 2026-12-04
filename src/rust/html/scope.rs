//! What a declaration's type names resolve against: the crate, the page's links, the generic
//! parameters in scope and the enclosing type.

use super::names::Names;

#[derive(Clone)]
pub(crate) struct Scope<'a> {
    pub(crate) krate: &'a str,
    pub(crate) names: &'a Names,
    /// Generic parameters in scope (type, lifetime and const names).
    pub(crate) params: Vec<String>,
    /// The id of the type whose `Self` this scope names.
    pub(crate) self_id: Option<String>,
}

impl<'a> Scope<'a> {
    pub(crate) fn new(krate: &'a str, names: &'a Names) -> Self {
        Self {
            krate,
            names,
            params: vec![],
            self_id: None,
        }
    }

    /// This scope with the given generic parameter names added.
    pub(crate) fn with(&self, extra: &[String]) -> Scope<'a> {
        let mut s = self.clone();
        s.params.extend(extra.iter().cloned());
        s
    }

    /// This scope with `Self` naming the type with the given id.
    pub(crate) fn with_self(&self, id: &str) -> Scope<'a> {
        let mut s = self.clone();
        s.self_id = Some(id.to_string());
        s
    }
}
