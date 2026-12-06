//! The type parameters in reach of a position, and the marking of each reference to one.
//!
//! A reference to a type parameter (the `T` of `List<T>`) is not a real type: it is marked as
//! [`Origin::TypeParam`] with no target. A [`Scope`] names the parameters a symbol sees: its own,
//! then those of the symbol that owns it, and so on outwards.
//!
//! Migration, per language, replaces:
//! - `php/types.rs`: `Scope` and `Scope::mark_all`, which marks each class's members.
//! - `dart/types.rs`: `mark_type_params`, `scope_symbol` and `mark_scoped`.
//! - `java/convert.rs`: `scope_vars` and the scope `member_symbol` builds for a member's own
//!   type parameters.
//! - `typescript/convert.rs`: `Scope` (its `of`, `extended` and `type_ref` methods).
//! - `dotnet/convert.rs`: `names_of`, `tparam_names` and the scope `type_params` opens.

use crate::model::{Origin, Param, Signature, Supertype, Symbol, TypeParam, TypeRef};
use std::collections::BTreeMap;

/// The names of the type parameters in reach of one position.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Scope {
    /// The names, in the order they were added.
    names: Vec<String>,
    /// The type parameter names in declaration order, for positional lookup. Dotnet uses it.
    type_names: Vec<String>,
    /// The method parameter names in declaration order, for positional lookup. Dotnet uses it.
    method_names: Vec<String>,
}

impl Scope {
    /// The scope a declaration opens with its own type parameters.
    pub fn of(params: &[TypeParam]) -> Self {
        Self {
            names: params.iter().map(|p| p.name.clone()).collect(),
            ..Self::default()
        }
    }

    /// The scope a declaration opens with the given parameter names, for a language that has only
    /// the names and not the parameters themselves.
    pub fn of_names(names: &[&str]) -> Self {
        Self {
            names: names.iter().map(|n| n.to_string()).collect(),
            ..Self::default()
        }
    }

    /// This scope with type parameter names added after its own, each also kept by position so
    /// [`Scope::type_param_at`] can find it. Dotnet's positional references need this. The names
    /// are in reach like any other.
    pub fn with_type_params(self, names: &[&str]) -> Self {
        Self {
            names: Self::appended(self.names, names),
            type_names: Self::appended(self.type_names, names),
            ..self
        }
    }

    /// This scope with method parameter names added after its own, each also kept by position so
    /// [`Scope::method_param_at`] can find it. Dotnet's positional references need this. The names
    /// are in reach like any other.
    pub fn with_method_params(self, names: &[&str]) -> Self {
        Self {
            names: Self::appended(self.names, names),
            method_names: Self::appended(self.method_names, names),
            ..self
        }
    }

    /// The type parameter name at a position, counting from 0 in declaration order.
    pub fn type_param_at(&self, index: usize) -> Option<&str> {
        self.type_names.get(index).map(String::as_str)
    }

    /// The method parameter name at a position, counting from 0 in declaration order.
    pub fn method_param_at(&self, index: usize) -> Option<&str> {
        self.method_names.get(index).map(String::as_str)
    }

    /// The names with more added after them.
    fn appended(names: Vec<String>, more: &[&str]) -> Vec<String> {
        names
            .into_iter()
            .chain(more.iter().map(|n| n.to_string()))
            .collect()
    }

    /// This scope with one more declaration's type parameters added after its own.
    pub fn extended(&self, params: &[TypeParam]) -> Self {
        self.joined(&Self::of(params))
    }

    /// This scope with an outer scope's names added after its own. The positional lists are those
    /// of this scope.
    pub fn joined(&self, outer: &Scope) -> Self {
        Self {
            names: self
                .names
                .iter()
                .chain(outer.names.iter())
                .cloned()
                .collect(),
            type_names: self.type_names.clone(),
            method_names: self.method_names.clone(),
        }
    }

    /// Whether a name is a type parameter in this scope.
    pub fn contains(&self, name: &str) -> bool {
        self.names.iter().any(|n| n == name)
    }

    /// Whether the scope holds no type parameter.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// The type reference with its origin marked as a type parameter when it names one in this
    /// scope, and its arguments marked in turn. A reference to a type parameter has no target.
    /// Nullable markers are ignored when the name is matched.
    pub fn mark(&self, t: TypeRef) -> TypeRef {
        let base = t.text.trim_matches('?').trim();
        let in_scope = t.args.is_empty() && self.contains(base);
        let args = t.args.into_iter().map(|a| self.mark(a)).collect();
        TypeRef {
            origin: if in_scope {
                Origin::TypeParam
            } else {
                t.origin
            },
            target: if in_scope { None } else { t.target },
            args,
            ..t
        }
    }

    /// The symbol with every type reference it carries marked: its type, its parameter, result and
    /// exception types, its supertypes, and the bounds and default of its type parameters.
    pub fn mark_symbol(&self, s: Symbol) -> Symbol {
        let signature = s.signature.map(|sig| Signature {
            params: sig
                .params
                .into_iter()
                .map(|p| Param {
                    ty: p.ty.map(|t| self.mark(t)),
                    ..p
                })
                .collect(),
            returns: sig.returns.map(|t| self.mark(t)),
            throws: sig.throws.into_iter().map(|t| self.mark(t)).collect(),
        });
        Symbol {
            ty: s.ty.map(|t| self.mark(t)),
            signature,
            supertypes: s
                .supertypes
                .into_iter()
                .map(|sup| Supertype {
                    ty: self.mark(sup.ty),
                    ..sup
                })
                .collect(),
            type_params: s
                .type_params
                .into_iter()
                .map(|tp| TypeParam {
                    bounds: tp.bounds.into_iter().map(|b| self.mark(b)).collect(),
                    default: tp.default.map(|d| self.mark(d)),
                    ..tp
                })
                .collect(),
            ..s
        }
    }

    /// Marks every symbol with the type parameters in reach of it: its own, then those of the
    /// symbol that owns it. A class's type parameters are therefore in scope in each of its
    /// members. A symbol with no parameter in reach is returned unchanged.
    pub fn mark_all(symbols: Vec<Symbol>) -> Vec<Symbol> {
        let owners: BTreeMap<String, Scope> = symbols
            .iter()
            .map(|s| (s.id.clone(), Self::of(&s.type_params)))
            .collect();
        symbols
            .into_iter()
            .map(|s| {
                let outer = s
                    .parent
                    .as_ref()
                    .and_then(|p| owners.get(p))
                    .cloned()
                    .unwrap_or_default();
                let scope = Self::of(&s.type_params).joined(&outer);
                if scope.is_empty() {
                    s
                } else {
                    scope.mark_symbol(s)
                }
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "scope.test.rs"]
mod tests;
