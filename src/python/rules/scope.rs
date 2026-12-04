//! MEMBER_BECAME_STATIC and MEMBER_BECAME_INSTANCE: a method stops or starts taking its receiver. A
//! method is instance-bound unless it is a `staticmethod` (modifier `static`) or a `classmethod`
//! (the adapter keeps that word as a raw modifier). A change of scope is reported once, under the
//! id of the scope the member moved to: a move to `static` or `classmethod` is
//! MEMBER_BECAME_STATIC.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema::modifiers_of;
use crate::ir::vocab::Modifier;
use anyhow::Result;
use rusqlite::Connection;

pub(super) const MESSAGE: &str = "member {symbol} changed scope: {detail}";

/// What a method binds its first argument to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    Instance,
    Class,
    Static,
}

impl Scope {
    fn word(self) -> &'static str {
        match self {
            Scope::Instance => "instance",
            Scope::Class => "classmethod",
            Scope::Static => "static",
        }
    }
}

fn scope_of(conn: &Connection, symbol_id: i64) -> Result<Scope> {
    for m in modifiers_of(conn, symbol_id)? {
        if m.modifier == Some(Modifier::Static) {
            return Ok(Scope::Static);
        }
        if m.source_keyword == "classmethod" {
            return Ok(Scope::Class);
        }
    }
    Ok(Scope::Instance)
}

/// Every method pair whose scope changed and whose new scope `wanted` accepts.
pub(super) fn check_scope(
    rule: &impl Rule,
    conn: &Connection,
    pair: SnapshotPair,
    wanted: fn(Scope) -> bool,
) -> Result<Vec<Finding>> {
    let cmp = Comparison::load(conn, pair)?;
    let mut out = Vec::new();
    for p in cmp
        .pairs()
        .into_iter()
        .filter(|p| p.go == "function" && p.gn == "function")
    {
        let old = scope_of(conn, p.old.id)?;
        let new = scope_of(conn, p.new.id)?;
        if old != new && wanted(new) {
            out.push(finding(
                rule,
                p.new,
                &format!("{} -> {}", old.word(), new.word()),
            ));
        }
    }
    Ok(out)
}

/// Catches an instance method that becomes a static method or a classmethod, so it no longer takes
/// the receiver. Old: `def m(self)`; new: `@staticmethod def m()`. Calls through an instance, such
/// as `obj.m()`, no longer bind the receiver as the first argument. Exceptions: a member whose
/// scope does not change, and a move from static to classmethod is reported here too.
pub struct MemberBecameStatic;

impl Rule for MemberBecameStatic {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "MEMBER_BECAME_STATIC"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        check_scope(self, conn, pair, |s| s != Scope::Instance)
    }
}
