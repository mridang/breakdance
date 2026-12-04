//! The type parameter rule: a public symbol gains a bound on one of its type parameters.

use super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// TYPE_PARAMETER_CONSTRAINT_ADDED catches a new bound on a type parameter that both sides declare.
///
/// Old: `public func store<T>(_ value: T)`. New: `public func store<T: Codable>(_ value: T)`. A
/// caller that
/// passes a type outside the new bound no longer compiles.
///
/// It breaks users because every call whose type argument does not meet the new bound is rejected.
/// Exceptions:
/// a type parameter that the old symbol did not have is a new parameter, not a new bound, so it is
/// not reported;
/// a bound that already existed is not reported again.
pub struct TypeParameterConstraintAdded;

impl Rule for TypeParameterConstraintAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "TYPE_PARAMETER_CONSTRAINT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} type parameter {name} gained constraint {bound}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in pairs(&old, &new) {
            for (name, bounds) in &after.type_params {
                let Some(old_bounds) = before.type_params.get(name) else {
                    continue;
                };
                for bound in bounds.difference(old_bounds) {
                    out.push(finding(
                        self,
                        after,
                        &[
                            ("kind", &after.kind),
                            ("symbol", &after.qualified_name),
                            ("name", name),
                            ("bound", bound),
                        ],
                    ));
                }
            }
        }
        Ok(out)
    }
}
