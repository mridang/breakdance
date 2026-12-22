//! One hit a comparison rule finds: the symbol it is about, what changed, and where it is declared.

use super::change::Change;
use super::spec::RuleSpec;
use super::symbol::Symbol;
use crate::ir::rule::{Finding, Origin, Precision};
use crate::ir::taxonomy::{Code, Facts, Impact, kind_word};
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
    language: String,
    parameter: Option<String>,
    modifier: Option<String>,
    before: Option<String>,
    after: Option<String>,
    /// How closely the location points at the symbol, when something decided it.
    precision: Option<Precision>,
    /// The qualified name of the symbol `located_at` took the location from.
    pinned_to: Option<String>,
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
    /// Whether `located_at` fixed the location, which `placed` then keeps.
    pinned: bool,
    side: Option<Origin>,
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
            pinned: false,
            side: None,
            extra: Vec::new(),
            subject: symbol.qualified().to_string(),
            given: Given {
                kind: Self::kind_of(symbol),
                name: symbol.name().to_string(),
                owner: symbol.parent().map(str::to_string),
                ..Given::default()
            },
        }
    }

    /// The kind a finding names the symbol by: its source kind, but `defined type` for a Go type
    /// declared without an equals sign, which is no alias of another type.
    fn kind_of(symbol: &Symbol) -> String {
        match symbol.source_kind() {
            "type_alias" if symbol.has_modifier("defined") => "defined_type".to_string(),
            kind => kind.to_string(),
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
        Hit {
            file,
            line,
            pinned: true,
            side: Some(Origin::Head),
            given: Given {
                precision: Some(Precision::own(line)),
                pinned_to: Some(symbol.qualified().to_string()),
                ..self.given
            },
            ..self
        }
    }

    /// The same hit, located where `symbol` is declared in the old snapshot, for a symbol that is
    /// gone although the new snapshot declares another one under its qualified name.
    pub(crate) fn located_at_base(self, symbol: &Symbol) -> Hit {
        Hit {
            side: Some(Origin::Base),
            ..self.located_at(symbol)
        }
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
            pinned: false,
            side: None,
            ..self
        }
    }

    /// The same hit naming its changed thing `name`, for a symbol whose own name leaves out what
    /// tells it apart, such as the parameter list of one overload.
    pub(crate) fn called(mut self, name: impl Into<String>) -> Hit {
        self.given.name = name.into();
        self
    }

    /// The same hit with the kind word that fills `{kind}` replaced.
    pub(crate) fn with_kind(self, kind: String) -> Hit {
        Hit { kind, ..self }
    }

    /// The same hit, placed where its symbol is declared. A symbol the new snapshot declares is
    /// placed there, whatever location the rule read; a symbol only the old snapshot declares is
    /// placed at its own location in the old one. A hit whose location `located_at` fixed keeps
    /// it. When the change finds no location for the symbol, the hit keeps its own.
    pub(crate) fn placed(mut self, change: &Change) -> Hit {
        self.given.package = change.package(&self.subject);
        self.given.language = change.language().to_string();
        self.given.namespace = change.namespace(&self.subject);
        if self
            .given
            .owner
            .as_deref()
            .is_some_and(|owner| change.is_namespace(owner))
        {
            self.given.owner = None;
        }
        if self.given.language == "dart" {
            // A Dart symbol id reads `package:name/file.dart#Owner.member`; a sentence names the owner.
            self.given.owner = self
                .given
                .owner
                .take()
                .map(|owner| match owner.rsplit_once('#') {
                    Some((_, name)) => name.to_string(),
                    None => owner,
                });
        }
        if self.pinned && self.file.is_some() {
            return self.pinned_within(change);
        }
        match change.locate(&self.subject) {
            Some(placement) => {
                // A hit pinned to a member without a location lands on its container.
                let placement = match self.given.pinned_to {
                    Some(_) => placement.enclosing(),
                    None => placement,
                };
                self.given.precision = Some(placement.precision);
                Hit {
                    file: Some(placement.file),
                    line: placement.line,
                    side: Some(placement.origin),
                    ..self
                }
            }
            None => {
                // A hit with no file still says which commit it is true of.
                let side = if change.new().declares(&self.subject) {
                    Some(Origin::Head)
                } else if change.old().declares(&self.subject) || self.file.is_some() {
                    Some(Origin::Base)
                } else {
                    None
                };
                Hit { side, ..self }
            }
        }
    }

    /// The same pinned hit, with a location that names only a file given the line of the type
    /// that encloses the pinned symbol in that file, read from the snapshot it was pinned in.
    fn pinned_within(mut self, change: &Change) -> Hit {
        let placement = self
            .given
            .pinned_to
            .as_deref()
            .filter(|_| self.line.is_none())
            .and_then(|name| change.locate_on(self.side?, name))
            .filter(|placement| Some(&placement.file) == self.file.as_ref());
        if let Some(placement) = placement {
            self.line = placement.line;
            self.given.precision = Some(placement.precision);
        }
        self
    }

    /// Turns the hit into a finding of the rule that declares `spec`, whose message is the
    /// sentence of its facts.
    pub(crate) fn into_finding(self, spec: &RuleSpec) -> Finding {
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
        // The snapshot's kind words are not the words a developer of the language uses.
        let message = Facts {
            kind: kind_word(&given.language, &facts.kind),
            ..facts.clone()
        }
        .sentence();
        Finding {
            rule: spec.id,
            severity: spec.severity,
            message,
            facts,
            symbol: self.symbol,
            precision: self
                .file
                .as_ref()
                .map(|_| given.precision.unwrap_or(Precision::own(self.line))),
            file: self.file,
            line: self.line,
            side: self.side,
        }
    }
}

#[cfg(test)]
#[path = "hit.test.rs"]
mod tests;
