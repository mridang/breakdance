//! The generic parameters an item declares, and the where-clause that bounds them.

use super::extras::Extras;
use super::generic::Generic;
use super::scope::Scope;
use super::where_clause::WhereClause;
use crate::model::{Symbol, TypeParam};

/// The generics of one declaration: its parameters and its where-clause.
pub(crate) struct Declared {
    pub(crate) gens: Vec<Generic>,
    pub(crate) wheres: WhereClause,
}

impl Declared {
    /// Adds the parameters to the symbol. A where-clause bound on a declared parameter merges into
    /// its bounds; every other predicate and each const parameter's type go to the extras.
    pub(crate) fn apply(&self, sym: &mut Symbol, extras: &mut Extras, sc: &Scope<'_>) {
        let mut consts = vec![];
        for g in &self.gens {
            if let Some(ty) = &g.konst {
                consts.push((g.name.clone(), ty.clone()));
            }
            sym.type_params.push(TypeParam {
                name: g.name.clone(),
                bounds: g.bounds.iter().map(|b| sc.type_ref(b)).collect(),
                variance: None,
                default: g.default.as_deref().map(|d| sc.type_ref(d)),
            });
        }
        let mut rest = vec![];
        for (lhs, bounds) in self.wheres.pairs() {
            match sym.type_params.iter_mut().find(|t| t.name == lhs) {
                Some(tp) => {
                    for b in bounds {
                        let r = sc.type_ref(&b);
                        if !tp.bounds.iter().any(|x| x.text == r.text) {
                            tp.bounds.push(r);
                        }
                    }
                }
                None => rest.push(format!("{lhs}: {}", bounds.join(" + "))),
            }
        }
        extras.const_params = consts;
        extras.where_rest = rest;
    }
}
