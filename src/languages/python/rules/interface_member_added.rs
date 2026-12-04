//! INTERFACE_MEMBER_ADDED: a public member is added to a Protocol, or an abstract member is added
//! to an abstract base class (`ABC`). Every class that implements the old container must now
//! define the new member. A member is new when its qualified name is absent from the old snapshot
//! and its container is present in both.

use super::facts::{Comparison, Container, Report};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::Visibility;
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public member added to a Protocol, or an abstract member added to an abstract base
/// class.
/// Old: `class P(Protocol)` with `a`; new: the same class with `a` and `b`.
/// Every class that implements the old protocol or abstract base class must now define `b`, or it
/// can no longer be instantiated or checked.
/// Exceptions: members that already existed, and containers that are neither Protocols nor abstract
/// base classes.
pub struct InterfaceMemberAdded;

impl Rule for InterfaceMemberAdded {
    fn id(&self) -> &'static str {
        "INTERFACE_MEMBER_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "{symbol} was added to {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let cmp = Comparison::load(conn, pair)?;
        let (old, new) = (cmp.old(), cmp.new());
        let report = Report::of(self);
        let added = new
            .symbols()
            .iter()
            .filter(|s| s.parent_id.is_some() && s.visibility == Some(Visibility::Public))
            .filter(|s| old.symbol(&s.qualified_name).is_none());
        added
            .map(|member| -> Result<Option<Finding>> {
                let Some(owner_new) = member.parent_id.and_then(|p| new.by_id(p)) else {
                    return Ok(None);
                };
                let Some(owner_old) = old.symbol(&owner_new.qualified_name) else {
                    return Ok(None);
                };
                let Some(container) = Container::of(conn, owner_old)? else {
                    return Ok(None);
                };
                if !container.requires(conn, member.id)? {
                    return Ok(None);
                }
                let detail = container.detail(&owner_new.qualified_name);
                Ok(Some(report.about(member, &detail)))
            })
            .collect::<Result<Vec<Option<Finding>>>>()
            .map(|found| found.into_iter().flatten().collect())
    }
}
