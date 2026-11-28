//! MEMBER_ADDED_TO_IMPLEMENTABLE: a public member is added to a Protocol, or an abstract member is
//! added to an abstract base class (`ABC`). Every class that implements the old container must now
//! define the new member. A member is new when its qualified name is absent from the old snapshot
//! and its container is present in both.

use super::view::finding;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema::{SymbolRow, modifiers_of, relations_of, symbols_of, type_row};
use crate::ir::vocab::{Modifier, RelationKind, SymbolKind, Visibility};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

pub struct MemberAddedToImplementable;

const MESSAGE: &str = "{symbol} was added to {detail}";

/// The old-side container kinds whose implementers a new member breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Container {
    /// Every member of a Protocol is required of its structural implementers.
    Protocol,
    /// Only an abstract member of an ABC is required of its subclasses.
    AbstractBase,
}

/// The container kind of an old-side symbol, or `None` when adding members breaks nothing.
fn container_of(conn: &Connection, owner: &SymbolRow) -> Result<Option<Container>> {
    if owner.kind == Some(SymbolKind::Protocol) {
        return Ok(Some(Container::Protocol));
    }
    if owner.kind != Some(SymbolKind::Class) {
        return Ok(None);
    }
    for relation in relations_of(conn, owner.id)? {
        if relation.kind != Some(RelationKind::Extends) {
            continue;
        }
        let text = type_row(conn, relation.type_id)?.text;
        if text == "ABC" || text == "abc.ABC" {
            return Ok(Some(Container::AbstractBase));
        }
    }
    Ok(None)
}

fn is_abstract(conn: &Connection, symbol_id: i64) -> Result<bool> {
    Ok(modifiers_of(conn, symbol_id)?
        .iter()
        .any(|m| m.modifier == Some(Modifier::Abstract)))
}

impl Rule for MemberAddedToImplementable {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::rules::python::testing::{base, class, member, package, run};
    use crate::model::{Kind, Symbol};

    fn protocol() -> Symbol {
        member("pkg.P", Kind::Protocol, "pkg")
    }

    /// The class `pkg.C` with an `ABC` base.
    fn abc() -> Symbol {
        let mut c = class("pkg.C", "pkg");
        c.supertypes.push(base("ABC"));
        c
    }

    #[test]
    fn a_member_added_to_a_protocol_is_one_finding() {
        let old = package(vec![protocol(), member("pkg.P.run", Kind::Method, "pkg.P")]);
        let new = package(vec![
            protocol(),
            member("pkg.P.run", Kind::Method, "pkg.P"),
            member("pkg.P.close", Kind::Method, "pkg.P"),
        ]);
        let findings = run(&MemberAddedToImplementable, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "pkg.P.close was added to protocol pkg.P"
        );
    }

    #[test]
    fn an_abstract_member_added_to_an_abc_is_one_finding() {
        let old = package(vec![abc()]);
        let mut run_method = member("pkg.C.run", Kind::Method, "pkg.C");
        run_method.modifiers.push("abstract".into());
        let new = package(vec![abc(), run_method]);
        let findings = run(&MemberAddedToImplementable, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "pkg.C.run was added to abstract base class pkg.C"
        );
    }

    #[test]
    fn a_concrete_member_added_to_an_abc_gives_no_finding() {
        let old = package(vec![abc()]);
        let new = package(vec![abc(), member("pkg.C.helper", Kind::Method, "pkg.C")]);
        assert!(run(&MemberAddedToImplementable, &old, &new).is_empty());
    }

    #[test]
    fn a_member_added_to_a_plain_class_gives_no_finding() {
        let old = package(vec![class("pkg.C", "pkg")]);
        let new = package(vec![
            class("pkg.C", "pkg"),
            member("pkg.C.run", Kind::Method, "pkg.C"),
        ]);
        assert!(run(&MemberAddedToImplementable, &old, &new).is_empty());
    }
}
