//! OBJECT_KIND_CHANGED (Griffe's ObjectChangedKindBreakage): a member at the same path has a
//! different Griffe kind on the two sides. Unresolved kinds are never paired, so they never match.

use super::facts::{Comparison, MemberPair, Report};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public member whose Griffe kind changes at the same path, such as a function that
/// becomes an attribute.
/// Old: `pkg.f` is a function; new: `pkg.f` is an attribute.
/// Callers that use the member in its old shape, such as calling it, fail once it has the new kind.
/// Exceptions: members whose kind has no Griffe equivalent are never paired, so they are never
/// compared.
pub struct ObjectKindChanged;

impl Rule for ObjectKindChanged {
    fn id(&self) -> &'static str {
        "OBJECT_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Kind
    }

    fn message(&self) -> &'static str {
        "{symbol} changed kind ({detail})"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let report = Report::of(self);
        Ok(Comparison::load(conn, pair)?
            .member_pairs()
            .into_iter()
            .filter(MemberPair::kind_changed)
            .map(|member| report.about(member.new, &member.kind_transition()))
            .collect())
    }
}
