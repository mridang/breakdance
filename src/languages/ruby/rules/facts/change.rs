//! One thing seen on both sides of a comparison, paired so a rule can ask how it changed.

use super::member::Member;
use crate::ir::rule::{Finding, Rule, render};

/// A value as it was in the old snapshot and as it is in the new one.
#[derive(Clone, Copy)]
pub(crate) struct Change<T> {
    /// The value in the old snapshot.
    pub(crate) old: T,
    /// The value in the new snapshot.
    pub(crate) new: T,
}

impl<T> Change<T> {
    /// Pairs the old value with the new one.
    pub(crate) fn pair(old: T, new: T) -> Self {
        Self { old, new }
    }
}

impl Change<Member<'_>> {
    /// The finding a rule reports for this change. The old symbol is the subject and the new one
    /// gives the file and line. `extra` fills the rule's own placeholders such as `{param}`.
    pub(crate) fn finding(&self, rule: &dyn Rule, extra: &[(&str, &str)]) -> Finding {
        let subject = self.old.row();
        let at = self.new.row();
        let kind = subject
            .kind
            .map(|k| k.as_str().to_string())
            .unwrap_or_else(|| subject.source_kind.clone());
        let vars: Vec<(&str, &str)> = [
            ("kind", kind.as_str()),
            ("symbol", subject.qualified_name.as_str()),
        ]
        .into_iter()
        .chain(extra.iter().copied())
        .collect();
        Finding {
            rule: rule.id(),
            severity: rule.severity(),
            symbol: subject.qualified_name.clone(),
            file: at.file.clone(),
            line: at.line,
            message: render(rule.message(), &vars),
        }
    }

    /// True when the member became narrower, such as public to private. Widening is not narrowing,
    /// and a member whose visibility is unknown on either side is not narrowed.
    pub(crate) fn visibility_narrowed(&self) -> bool {
        match (self.old.visibility_rank(), self.new.visibility_rank()) {
            (Some(before), Some(after)) => after < before,
            _ => false,
        }
    }

    /// True when a public class or module changes into the other of the two.
    pub(crate) fn changes_namespace_kind(&self) -> bool {
        match (self.old.kind(), self.new.kind()) {
            (Some(before), Some(after)) => {
                before != after
                    && self.old.is_namespace()
                    && self.new.is_namespace()
                    && !self.old.is_private()
            }
            _ => false,
        }
    }
}
