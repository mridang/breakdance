//! The type parameter rule: a public symbol gains a bound on one of its type parameters.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// GENERIC_CONSTRAINT_ADDED catches a new bound on a type parameter that both sides declare.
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
pub struct GenericConstraintAdded;

impl Rule for GenericConstraintAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Added
    }

    fn id(&self) -> &'static str {
        "GENERIC_CONSTRAINT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} type parameter {name} gained constraint {bound}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .flat_map(|c| {
                c.added_type_bounds().into_iter().map(move |(name, bound)| {
                    c.new().finding(
                        self,
                        &[
                            ("kind", &c.new().kind),
                            ("symbol", &c.new().qualified_name),
                            ("name", name),
                            ("bound", bound),
                        ],
                    )
                })
            })
            .collect())
    }
}
