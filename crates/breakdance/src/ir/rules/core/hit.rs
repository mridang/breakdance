//! One hit a comparison rule finds: the symbol it is about, what changed, and where it is declared.

use super::change::Change;
use super::spec::RuleSpec;
use super::symbol::Symbol;
use crate::ir::rule::{Finding, render};
use crate::ir::taxonomy::{Code, Facts, Impact};
use std::cmp::Ordering;
use std::collections::BTreeSet;

/// The structured values a hit collects for [`Facts`]. Comparisons ignore them, so adding them
/// never changes which hits count as repeats.
#[derive(Default)]
struct Given {
    code: Option<Code>,
    impact: Option<Impact>,
    kind: String,
    name: String,
    owner: Option<String>,
    namespace: Option<String>,
    package: Option<String>,
    parameter: Option<String>,
    modifier: Option<String>,
    before: Option<String>,
    after: Option<String>,
}

impl PartialEq for Given {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Given {}

impl PartialOrd for Given {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Given {
    fn cmp(&self, _: &Self) -> Ordering {
        Ordering::Equal
    }
}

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
    given: Given,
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
            given: Given {
                kind: symbol.source_kind().to_string(),
                name: symbol.name().to_string(),
                owner: symbol.parent().map(str::to_string),
                ..Given::default()
            },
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

    /// The same hit reporting `code`, for a rule that declares several.
    pub(crate) fn code(mut self, code: Code) -> Hit {
        self.given.code = Some(code);
        self
    }

    /// The same hit with an impact other than its code's default.
    pub(crate) fn impact(mut self, impact: Impact) -> Hit {
        self.given.impact = Some(impact);
        self
    }

    /// The same hit about the parameter called `name`.
    pub(crate) fn parameter(mut self, name: impl Into<String>) -> Hit {
        self.given.parameter = Some(name.into());
        self
    }

    /// The same hit about the modifier `word`, as the taxonomy spells it.
    pub(crate) fn modifier(mut self, word: impl Into<String>) -> Hit {
        self.given.modifier = Some(word.into());
        self
    }

    /// The same hit with the text before the change.
    pub(crate) fn before(mut self, text: impl Into<String>) -> Hit {
        self.given.before = Some(text.into());
        self
    }

    /// The same hit with the text after the change.
    pub(crate) fn after(mut self, text: impl Into<String>) -> Hit {
        self.given.after = Some(text.into());
        self
    }

    /// The same hit with the old and the new text.
    pub(crate) fn change(self, before: impl Into<String>, after: impl Into<String>) -> Hit {
        self.before(before).after(after)
    }

    /// The same hit whose changed thing is `member`: its name and kind, held by the symbol the
    /// hit was about.
    pub(crate) fn member(mut self, member: &Symbol) -> Hit {
        self.given.owner = Some(self.subject.clone());
        self.given.name = member.name().to_string();
        self.given.kind = member.source_kind().to_string();
        self
    }

    /// The same hit naming its changed thing, for a member that no symbol describes.
    pub(crate) fn member_named(mut self, kind: &str, name: impl Into<String>) -> Hit {
        self.given.owner = Some(self.subject.clone());
        self.given.name = name.into();
        self.given.kind = kind.to_string();
        self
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
    pub(crate) fn placed(mut self, change: &Change) -> Hit {
        self.given.package = change.package(&self.subject);
        self.given.namespace = change.namespace(&self.subject);
        if self
            .given
            .owner
            .as_deref()
            .is_some_and(|owner| change.is_namespace(owner))
        {
            self.given.owner = None;
        }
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
        let given = self.given;
        let code = match (given.code, spec.codes) {
            (Some(code), _) => code,
            (None, [only]) => *only,
            (None, codes) => {
                debug_assert!(codes.len() == 1, "{}: a hit chose no code", spec.id);
                codes[0]
            }
        };
        debug_assert!(spec.codes.contains(&code), "{}: undeclared code", spec.id);
        let mut facts = Facts::new(code, given.kind, given.name);
        if let Some(word) = given.modifier {
            facts = facts.with_modifier(word);
        }
        facts.impact = given.impact.unwrap_or(facts.impact);
        facts.owner = given.owner;
        facts.namespace = given.namespace;
        facts.package = given.package;
        facts.parameter = given.parameter;
        facts.before = given.before;
        facts.after = given.after;
        Finding {
            rule: spec.id,
            severity: spec.severity,
            message,
            facts,
            symbol: self.symbol,
            file: self.file,
            line: self.line,
        }
    }
}

#[cfg(test)]
#[path = "hit.test.rs"]
mod tests;
