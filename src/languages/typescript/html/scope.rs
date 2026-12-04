//! The type parameter names in reach of an entry, and the type references they resolve to.

use crate::model::{Origin, TypeParam, TypeRef};

/// The type parameter names in reach at one entry.
#[derive(Clone, Default)]
pub(crate) struct Scope(Vec<String>);

impl Scope {
    /// The scope a declaration's own type parameters open.
    pub(crate) fn of(params: &[TypeParam]) -> Self {
        Self(params.iter().map(|t| t.name.clone()).collect())
    }

    /// This scope with one more declaration's type parameters added.
    pub(crate) fn extended(&self, params: &[TypeParam]) -> Self {
        let mut names = self.0.clone();
        names.extend(params.iter().map(|t| t.name.clone()));
        Self(names)
    }

    /// A type reference to `text`, marked as a type parameter when the scope names it.
    pub(crate) fn type_ref(&self, text: &str) -> TypeRef {
        let origin = if self.0.iter().any(|s| s == text) {
            Origin::TypeParam
        } else {
            Origin::Unknown
        };
        TypeRef {
            text: text.to_string(),
            origin,
            target: None,
            args: vec![],
            nullable: None,
        }
    }
}
