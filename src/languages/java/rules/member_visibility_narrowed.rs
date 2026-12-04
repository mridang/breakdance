//! The MEMBER_VISIBILITY_NARROWED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::facts::{Side, rank};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// A member of a public container keeps its id and narrows from public or protected to a lower
/// access level.
fn member_less_accessible(old: &Side, new: &Side) -> Vec<String> {
    let mut out = Vec::new();
    for container in old.symbols() {
        if !old.is_public(&container.qualified) {
            continue;
        }
        for member in old.own_members(&container.qualified) {
            let narrows_kind = matches!(
                member.kind,
                Some(
                    SymbolKind::Method
                        | SymbolKind::Field
                        | SymbolKind::Constant
                        | SymbolKind::Constructor
                        | SymbolKind::EnumMember
                )
            );
            if !narrows_kind {
                continue;
            }
            let Some(now) = new.get(&member.qualified) else {
                continue;
            };
            if now.kind != member.kind {
                continue;
            }
            if let (Some(ro), Some(rn)) = (rank(member.visibility), rank(now.visibility)) {
                if ro >= 2 && rn < ro {
                    out.push(member.qualified.clone());
                }
            }
        }
    }
    out
}

/// Catches a public or protected method, constructor, field, constant or enum constant of a public
/// class that narrows to a lower access level.
/// Example: `public void run()` becomes `private void run()`.
/// It breaks users because callers outside the class can no longer reach the member.
/// Exceptions: members of a non-public container, and members whose kind changed on the same id.
pub struct MemberVisibilityNarrowed;

impl Rule for MemberVisibilityNarrowed {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Narrowed
    }

    fn id(&self) -> &'static str {
        "MEMBER_VISIBILITY_NARROWED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became less accessible"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, member_less_accessible)
    }
}
