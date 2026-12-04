//! The shared rule shape: each breakage class is a `Spec` that finds its hits, and `Typed` adapts
//! it to `Rule`.

use super::hit::Hit;
use super::load::load;
use super::side::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use anyhow::Result;
use rusqlite::Connection;
use std::marker::PhantomData;

/// One breakage class: its id, severity, message and the comparison that finds it.
pub(crate) trait Spec {
    /// Stable identifier of the rule, upper snake case.
    const ID: &'static str;
    /// How serious a hit of this rule is.
    const SEVERITY: Severity;
    /// Message template with the `{kind}` and `{symbol}` placeholders.
    const MESSAGE: &'static str;
    /// Compares the two sides and returns every hit.
    fn hits(old: &Side, new: &Side) -> Vec<Hit>;
}

/// Adapts a `Spec` to the `Rule` trait.
pub(crate) struct Typed<S>(PhantomData<S>);

impl<S: Spec + 'static> Typed<S> {
    /// Boxes the rule for the registry.
    pub(crate) fn boxed() -> Box<dyn Rule> {
        Box::new(Typed::<S>(PhantomData))
    }
}

impl<S: Spec + 'static> Rule for Typed<S> {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        S::ID
    }

    fn severity(&self) -> Severity {
        S::SEVERITY
    }

    fn message(&self) -> &'static str {
        S::MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = load(conn, pair.old)?;
        let new = load(conn, pair.new)?;
        Ok(S::hits(&old, &new)
            .into_iter()
            .map(|hit| finding::<S>(hit))
            .collect())
    }
}

/// Turns a hit into a finding, filling the message template with the hit's values.
fn finding<S: Spec>(hit: Hit) -> Finding {
    let mut vars: Vec<(&str, &str)> =
        vec![("kind", hit.kind.as_str()), ("symbol", hit.symbol.as_str())];
    vars.extend(hit.extra.iter().map(|(key, value)| (*key, value.as_str())));
    Finding {
        rule: S::ID,
        severity: S::SEVERITY,
        message: render(S::MESSAGE, &vars),
        symbol: hit.symbol.clone(),
        file: hit.file,
        line: hit.line,
    }
}
