//! The where-clause of a declaration, read as `lhs: bounds` predicates.

use super::text::Text;

/// The text of a where-clause, with or without its `where` keyword.
pub(crate) struct WhereClause(pub(crate) String);

impl WhereClause {
    /// Each predicate of the clause: its left side and its `+`-separated bounds, in order.
    pub(crate) fn pairs(&self) -> Vec<(String, Vec<String>)> {
        let t = self.0.trim();
        let body = t.strip_prefix("where").unwrap_or(t);
        Text(body)
            .split_top(',')
            .iter()
            .filter_map(|p| {
                let (lhs, rhs) = Text(p).split_colon()?;
                Some((lhs, Text(&rhs).split_top('+')))
            })
            .collect()
    }
}
