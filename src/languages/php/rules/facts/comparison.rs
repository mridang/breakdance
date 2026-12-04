//! The two snapshots a rule compares, old and new, and the findings a rule draws from them.

use crate::ir::rule::{Finding, Rule, SnapshotPair, render};
use crate::languages::php::rules::facts::addition::Addition;
use crate::languages::php::rules::facts::change::Change;
use crate::languages::php::rules::facts::hit::Hit;
use crate::languages::php::rules::facts::snapshot::Snapshot;
use anyhow::Result;
use rusqlite::Connection;

/// The old and the new snapshot of one comparison.
#[derive(Debug, Clone)]
pub(crate) struct Comparison {
    pub(crate) old: Snapshot,
    pub(crate) new: Snapshot,
}

impl Comparison {
    /// Loads both snapshots of the pair from the store.
    pub(crate) fn load(conn: &Connection, pair: SnapshotPair) -> Result<Self> {
        Ok(Comparison {
            old: Snapshot::load(conn, pair.old)?,
            new: Snapshot::load(conn, pair.new)?,
        })
    }

    /// The changes of every symbol that exists in both snapshots under the same qualified name.
    pub(crate) fn changes(&self) -> impl Iterator<Item = Change<'_>> {
        self.old.iter().filter_map(move |(qualified, old)| {
            self.new.symbol(qualified).map(|new| Change {
                comparison: self,
                qualified,
                old,
                new,
            })
        })
    }

    /// The symbols that exist in the new snapshot only.
    pub(crate) fn additions(&self) -> impl Iterator<Item = Addition<'_>> {
        self.new
            .iter()
            .filter(|(qualified, _)| !self.old.contains(qualified))
            .map(move |(qualified, symbol)| Addition {
                comparison: self,
                qualified,
                symbol,
            })
    }

    /// Runs the grading over every change and turns each detail it returns into a finding of the
    /// rule, in the order the changes come.
    pub(crate) fn judge<R: Rule>(
        &self,
        rule: &R,
        grade: impl Fn(&Change<'_>) -> Vec<String>,
    ) -> Vec<Finding> {
        let hits = self
            .changes()
            .flat_map(|change| {
                let qualified = change.qualified;
                grade(&change)
                    .into_iter()
                    .map(move |detail| Hit::new(qualified, detail))
                    .collect::<Vec<Hit>>()
            })
            .collect();
        self.findings(rule, hits)
    }

    /// Runs the grading over every addition and turns each detail it returns into a finding of
    /// the rule, in the order the additions come.
    pub(crate) fn judge_added<R: Rule>(
        &self,
        rule: &R,
        grade: impl Fn(&Addition<'_>) -> Vec<String>,
    ) -> Vec<Finding> {
        let hits = self
            .additions()
            .flat_map(|addition| {
                let qualified = addition.qualified;
                grade(&addition)
                    .into_iter()
                    .map(move |detail| Hit::new(qualified, detail))
                    .collect::<Vec<Hit>>()
            })
            .collect();
        self.findings(rule, hits)
    }

    /// Renders each hit as a finding of the rule, with the file and line of the old symbol.
    fn findings<R: Rule>(&self, rule: &R, hits: Vec<Hit>) -> Vec<Finding> {
        hits.into_iter()
            .map(|hit| {
                let (file, line) = self
                    .old
                    .symbol(&hit.symbol)
                    .map_or((None, None), |s| (s.file.clone(), s.line));
                Finding {
                    rule: rule.id(),
                    severity: rule.severity(),
                    message: render(
                        rule.message(),
                        &[("symbol", &hit.symbol), ("detail", &hit.detail)],
                    ),
                    symbol: hit.symbol,
                    file,
                    line,
                }
            })
            .collect()
    }
}
