//! The Dart rule that the written type of a parameter of a shared callable changed incompatibly.

use super::facts::{Facts, Hits, TypeChange};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A parameter whose written type changes so that old arguments no longer fit. The parameter is
/// matched by name, or by a shared positional slot. A parameter with `dynamic` on either side is
/// not graded.
///
/// Example: `void show(int count)` becomes `void show(String count)`. Callers that pass an `int`
/// stop compiling. A widening such as `int` to `num` is accepted, because old arguments still fit.
pub struct ParameterTypeChanged;

impl Rule for ParameterTypeChanged {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "PARAMETER_TYPE_CHANGED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a type change.
    fn category(&self) -> Category {
        Category::Type
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} changed the type of parameter {detail}"
    }

    /// Reports every matched parameter pair whose type change old arguments do not survive.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .flat_map(|q| {
                facts
                    .old
                    .params_of(q)
                    .iter()
                    .flat_map(|o| {
                        facts
                            .new
                            .params_of(q)
                            .iter()
                            .filter(move |n| {
                                let by_name = o.name == n.name;
                                let by_position =
                                    o.pos == n.pos && o.is_positional() && n.is_positional();
                                (by_name || by_position) && o.ty != n.ty
                            })
                            .filter(|n| TypeChange::new(&o.ty, &n.ty).breaks_argument(&facts.hier))
                            .map(|n| {
                                let detail = format!("{}: {} -> {}", o.name, o.ty, n.ty);
                                facts.hit_at_new(q, detail)
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
