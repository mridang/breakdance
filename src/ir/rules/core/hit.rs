//! One hit a comparison rule finds: the symbol it is about, what changed, and where it is declared.

use super::change::Change;
use super::spec::RuleSpec;
use super::symbol::Symbol;
use crate::ir::rule::{Finding, render};
use std::collections::BTreeSet;

/// A symbol a comparison rule reports, with the detail that the finding's message shows and any
/// further placeholder values the rule's message names. Hits order by symbol, kind, detail,
/// location, the extra values and then the subject.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Hit {
    symbol: String,
    kind: String,
    detail: String,
    file: Option<String>,
    line: Option<i64>,
    extra: Vec<(&'static str, String)>,
    /// The qualified name of the symbol the hit is about, which `with_symbol` leaves alone, so
    /// `placed` can find the symbol in either snapshot.
    subject: String,
}

impl Hit {
    /// A hit about `symbol`, located where the symbol is declared.
    pub(crate) fn about(symbol: &Symbol, detail: String) -> Hit {
        let (file, line) = symbol.location();
        Hit {
            symbol: symbol.qualified().to_string(),
            kind: symbol.display_kind(),
            detail,
            file,
            line,
            extra: Vec::new(),
            subject: symbol.qualified().to_string(),
        }
    }

    /// A hit about `symbol` whose detail is the symbol's own unqualified name.
    pub(crate) fn named(symbol: &Symbol) -> Hit {
        Hit::about(symbol, symbol.name().to_string())
    }

    /// The same hit, located where `symbol` is declared instead, such as a member of the
    /// container the hit names.
    pub(crate) fn located_at(self, symbol: &Symbol) -> Hit {
        let (file, line) = symbol.location();
        Hit { file, line, ..self }
    }

    /// A hit about `symbol` with no detail, for a message that names only its own placeholders.
    pub(crate) fn at(symbol: &Symbol) -> Hit {
        Hit::about(symbol, String::new())
    }

    /// The hits in order, each once, for a rule whose findings are sorted and never repeat.
    pub(crate) fn distinct(hits: Vec<Hit>) -> Vec<Hit> {
        hits.into_iter()
            .collect::<BTreeSet<Hit>>()
            .into_iter()
            .collect()
    }

    /// The hits in the order they were found, without any whose symbol and detail repeat an
    /// earlier hit's, for a rule that reports each change of a symbol once.
    pub(crate) fn first_per_detail(hits: Vec<Hit>) -> Vec<Hit> {
        let keys: Vec<(String, String)> = hits
            .iter()
            .map(|hit| (hit.symbol.clone(), hit.detail.clone()))
            .collect();
        hits.into_iter()
            .enumerate()
            .filter(|(i, _)| !keys[..*i].contains(&keys[*i]))
            .map(|(_, hit)| hit)
            .collect()
    }

    /// The same hit reported under another symbol name, such as a member path that leaves out
    /// the parameter list an overload's qualified name carries.
    pub(crate) fn with_symbol(self, symbol: impl Into<String>) -> Hit {
        Hit {
            symbol: symbol.into(),
            ..self
        }
    }

    /// The same hit with one more placeholder value, which fills `{key}` in the message.
    pub(crate) fn with(self, key: &'static str, value: impl Into<String>) -> Hit {
        Hit {
            extra: self
                .extra
                .into_iter()
                .chain([(key, value.into())])
                .collect(),
            ..self
        }
    }

    /// The same hit with no location, for a symbol that the old snapshot does not declare.
    pub(crate) fn unlocated(self) -> Hit {
        Hit {
            file: None,
            line: None,
            ..self
        }
    }

    /// The same hit with the kind word that fills `{kind}` replaced.
    pub(crate) fn with_kind(self, kind: String) -> Hit {
        Hit { kind, ..self }
    }

    /// The same hit, placed at the nearest location that still exists. A hit whose symbol the new
    /// snapshot declares keeps the location its rule gave it; otherwise the change picks the
    /// symbol in the new snapshot, its nearest located ancestor there, or the symbol in the old
    /// snapshot. When none of them has a location, the hit keeps its own.
    pub(crate) fn placed(self, change: &Change) -> Hit {
        if self.file.is_some() && change.new().declares(&self.subject) {
            return self;
        }
        match change.nearest_location(&self.subject) {
            Some((file, line)) => Hit {
                file: Some(file),
                line,
                ..self
            },
            None => self,
        }
    }

    /// Turns the hit into a finding of the rule that declares `spec`, filling the message template
    /// with the hit's values.
    pub(crate) fn into_finding(self, spec: &RuleSpec) -> Finding {
        let vars: Vec<(&str, &str)> = [
            ("kind", self.kind.as_str()),
            ("symbol", self.symbol.as_str()),
            ("detail", self.detail.as_str()),
        ]
        .into_iter()
        .chain(self.extra.iter().map(|(key, value)| (*key, value.as_str())))
        .collect();
        let message = render(spec.message, &vars);
        Finding {
            rule: spec.id,
            severity: spec.severity,
            message,
            symbol: self.symbol,
            file: self.file,
            line: self.line,
        }
    }
}

#[cfg(test)]
#[path = "hit.test.rs"]
mod tests;
