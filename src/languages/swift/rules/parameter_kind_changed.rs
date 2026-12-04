//! The passing rules: a parameter changes between a labelled and an unlabelled form, or how it is
//! passed.

use super::facts::{by_reference, matched_params};
use super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_KIND_CHANGED catches a parameter whose kind changes between labelled, unlabelled and
/// variadic forms.
///
/// Old: `func log(_ message: String)`. New: `func log(message: String)`. Calls that omit the label
/// stop compiling.
///
/// It breaks users because the call shape the parameter accepts changes. Exceptions: a change that
/// involves passing by reference is left to PARAMETER_REFERENCE_CHANGED, so it is not reported
/// here.
pub struct ParameterKindChanged;

impl Rule for ParameterKindChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Signature
    }

    fn id(&self) -> &'static str {
        "PARAMETER_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} parameter {name} changed kind from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (before, after) in pairs(&old, &new) {
            for (a, b) in matched_params(before, after) {
                if !by_reference(a) && !by_reference(b) && a.source_kind != b.source_kind {
                    out.push(finding(
                        self,
                        after,
                        &[
                            ("symbol", &after.qualified_name),
                            ("name", &b.name),
                            ("from", &a.source_kind),
                            ("to", &b.source_kind),
                        ],
                    ));
                }
            }
        }
        Ok(out)
    }
}
