//! MEMBER_ADDED_TO_IMPLEMENTABLE: a public member is added to a Protocol, or an abstract member is
//! added to an abstract base class (`ABC`). Every class that implements the old container must now
//! define the new member. A member is new when its qualified name is absent from the old snapshot
//! and its container is present in both.

use super::container::{Container, container_of, is_abstract};
use super::view::finding;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema::{SymbolRow, symbols_of};
use crate::ir::vocab::Visibility;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

/// Catches a public member added to a Protocol, or an abstract member added to an abstract base
/// class.
/// Old: `class P(Protocol)` with `a`; new: the same class with `a` and `b`.
/// Every class that implements the old protocol or abstract base class must now define `b`, or it
/// can no longer be instantiated or checked.
/// Exceptions: members that already existed, and containers that are neither Protocols nor abstract
/// base classes.
pub struct MemberAddedToImplementable;

const MESSAGE: &str = "{symbol} was added to {detail}";

impl Rule for MemberAddedToImplementable {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "MEMBER_ADDED_TO_IMPLEMENTABLE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old_rows = symbols_of(conn, pair.old)?;
        let new_rows = symbols_of(conn, pair.new)?;
        let old_names: HashSet<&str> = old_rows.iter().map(|s| s.qualified_name.as_str()).collect();
        let old_by_name: HashMap<&str, &SymbolRow> = old_rows
            .iter()
            .map(|s| (s.qualified_name.as_str(), s))
            .collect();
        let new_by_id: HashMap<i64, &SymbolRow> = new_rows.iter().map(|s| (s.id, s)).collect();
        let mut out = Vec::new();
        for member in new_rows
            .iter()
            .filter(|s| s.parent_id.is_some() && s.visibility == Some(Visibility::Public))
            .filter(|s| !old_names.contains(s.qualified_name.as_str()))
        {
            let Some(owner_new) = member.parent_id.and_then(|p| new_by_id.get(&p)) else {
                continue;
            };
            let Some(owner_old) = old_by_name.get(owner_new.qualified_name.as_str()) else {
                continue;
            };
            let detail = match container_of(conn, owner_old)? {
                None => continue,
                Some(Container::Protocol) => {
                    format!("protocol {}", owner_new.qualified_name)
                }
                Some(Container::AbstractBase) => {
                    if !is_abstract(conn, member.id)? {
                        continue;
                    }
                    format!("abstract base class {}", owner_new.qualified_name)
                }
            };
            out.push(finding(self, member, &detail));
        }
        Ok(out)
    }
}
