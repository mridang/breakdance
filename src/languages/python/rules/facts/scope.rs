//! Whether a method binds its receiver: the scope a method is compared by.

use super::comparison::Comparison;
use super::member_pair::MemberPair;
use super::report::Report;
use crate::ir::rule::{Finding, Rule};
use crate::ir::schema::modifiers_of;
use crate::ir::vocab::Modifier;
use anyhow::Result;
use rusqlite::Connection;

/// What a method binds its first argument to. A method is instance-bound unless it is a
/// `staticmethod` (modifier `static`) or a `classmethod` (the adapter keeps that word as a raw
/// modifier).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// The method takes the instance as its receiver.
    Instance,
    /// The method takes the class as its receiver.
    Class,
    /// The method takes no receiver.
    Static,
}

impl Scope {
    /// The scope of a method, read from its modifiers.
    pub fn of(conn: &Connection, symbol_id: i64) -> Result<Scope> {
        let modifiers = modifiers_of(conn, symbol_id)?;
        Ok(modifiers
            .iter()
            .find_map(|m| {
                if m.modifier == Some(Modifier::Static) {
                    Some(Scope::Static)
                } else if m.source_keyword == "classmethod" {
                    Some(Scope::Class)
                } else {
                    None
                }
            })
            .unwrap_or(Scope::Instance))
    }

    /// The word a finding prints for the scope.
    pub fn word(self) -> &'static str {
        match self {
            Scope::Instance => "instance",
            Scope::Class => "classmethod",
            Scope::Static => "static",
        }
    }
}

impl Comparison {
    /// Every method pair whose scope changed and whose new scope `wanted` accepts, reported under
    /// the rule with the detail `old -> new`.
    pub fn scope_findings(
        &self,
        conn: &Connection,
        rule: &dyn Rule,
        wanted: fn(Scope) -> bool,
    ) -> Result<Vec<Finding>> {
        let report = Report::of(rule);
        self.member_pairs()
            .into_iter()
            .filter(MemberPair::is_function)
            .map(|pair| -> Result<Option<Finding>> {
                let old = Scope::of(conn, pair.old.id)?;
                let new = Scope::of(conn, pair.new.id)?;
                Ok((old != new && wanted(new))
                    .then(|| report.about(pair.new, &format!("{} -> {}", old.word(), new.word()))))
            })
            .collect::<Result<Vec<Option<Finding>>>>()
            .map(|found| found.into_iter().flatten().collect())
    }
}
