//! How a Ruby parameter is passed, and how the parameters of a callable change between the two
//! sides of a pair.

use crate::ir::load::map_param_kind;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::ParamKind;
use crate::model;

/// The kinds of a positional parameter, required or optional.
const POSITIONAL: [ParamKind; 2] = [ParamKind::PositionalOnly, ParamKind::PositionalOrKeyword];

/// The kind of a keyword-only parameter.
const KEYWORD: [ParamKind; 1] = [ParamKind::KeywordOnly];

/// The Ruby facts of a parameter.
pub(crate) trait Passing {
    /// The normalised kind of the parameter, read from the word the source recorded. A block
    /// parameter has none.
    fn passing(&self) -> Option<ParamKind>;
}

impl Passing for Param {
    fn passing(&self) -> Option<ParamKind> {
        let word = serde_json::Value::String(self.kind().to_string());
        serde_json::from_value::<model::ParamKind>(word)
            .ok()
            .and_then(map_param_kind)
    }
}

/// How Ruby writes the way a parameter is passed: `positional`, `keyword`, `*args` or `**opts`.
pub(crate) fn passing_word(kind: ParamKind) -> &'static str {
    match kind {
        ParamKind::PositionalOnly | ParamKind::PositionalOrKeyword => "positional",
        ParamKind::KeywordOnly => "keyword",
        ParamKind::VarPositional => "*args",
        ParamKind::VarKeyword => "**opts",
    }
}

/// The parameters of a callable, grouped by how they are passed.
pub(crate) trait Takes {
    /// The parameters of one of `kinds`, in declaration order.
    fn passed_as(&self, kinds: &[ParamKind]) -> Vec<&Param>;

    /// Whether the callable has a parameter of the kind.
    fn takes(&self, kind: ParamKind) -> bool;
}

impl Takes for Symbol {
    fn passed_as(&self, kinds: &[ParamKind]) -> Vec<&Param> {
        let found = self.params().iter();
        found
            .filter(|p| p.passing().is_some_and(|kind| kinds.contains(&kind)))
            .collect()
    }

    fn takes(&self, kind: ParamKind) -> bool {
        !self.passed_as(&[kind]).is_empty()
    }
}

/// How the parameters of a callable change from the old side of a pair to the new one.
pub(crate) trait Reshaped<'a> {
    /// Each old parameter with the new parameter of the same name, when there is one.
    fn same_named(self) -> Vec<(&'a Param, &'a Param)>;

    /// Names of parameters a caller can no longer pass, or whose catch-all went away. A removed
    /// positional is fine when the new side takes a rest parameter, a removed keyword when it takes
    /// `**opts`.
    fn removed_params(self) -> Vec<&'a str>;

    /// Each old keyword that was renamed to another keyword (see `SymbolPair::renamed_keywords`).
    /// Nothing is renamed when the new side takes `**opts`, which still accepts the old name.
    fn renamed(self) -> Vec<(&'a Param, &'a Param)>;

    /// Names of required parameters the new side asks for that the old side did not require: the
    /// first required positional the old side had no parameter of that name for, then each required keyword the old side had no
    /// keyword of that name for. A keyword that lost its default is a changed parameter, not a new one.
    fn added_required(self) -> Vec<&'a str>;

    /// Parameters whose declared type text differs, as (name, old type, new type). Positionals are
    /// compared by position and only when the count is the same; keywords by name.
    fn retyped(self) -> Vec<(&'a str, &'a str, &'a str)>;
}

impl<'a> SymbolPair<'a> {
    /// Whether the catch-all of `kind` on the old side is now the other catch-all on the new side,
    /// which the kind rule reports as one change.
    pub(crate) fn swapped_catch_all(old: &Symbol, new: &Symbol, kind: ParamKind) -> bool {
        let other = match kind {
            ParamKind::VarPositional => ParamKind::VarKeyword,
            _ => ParamKind::VarPositional,
        };
        old.takes(kind) && !new.takes(kind) && new.takes(other) && !old.takes(other)
    }

    /// The catch-all parameter pairs that swapped kind: old `*args` now `**opts`, or the reverse.
    pub(crate) fn swapped_catch_alls(self) -> Vec<(&'a Param, &'a Param)> {
        [ParamKind::VarPositional, ParamKind::VarKeyword]
            .into_iter()
            .filter(|&kind| Self::swapped_catch_all(self.old, self.new, kind))
            .filter_map(|kind| {
                let other = match kind {
                    ParamKind::VarPositional => ParamKind::VarKeyword,
                    _ => ParamKind::VarPositional,
                };
                Some((
                    *self.old.passed_as(&[kind]).first()?,
                    *self.new.passed_as(&[other]).first()?,
                ))
            })
            .collect()
    }
}

impl<'a> Reshaped<'a> for SymbolPair<'a> {
    fn same_named(self) -> Vec<(&'a Param, &'a Param)> {
        let found = self.params_from_old().into_iter();
        found.filter_map(|(o, n)| Some((o, n?))).collect()
    }

    fn renamed(self) -> Vec<(&'a Param, &'a Param)> {
        let open = self.new.takes(ParamKind::VarKeyword);
        let renamed = self.renamed_keywords().into_iter();
        renamed
            .filter(|(_, new)| !open && new.passing() == Some(ParamKind::KeywordOnly))
            .collect()
    }

    fn removed_params(self) -> Vec<&'a str> {
        let (old, new) = (self.old, self.new);
        let (before, after) = (old.passed_as(&POSITIONAL), new.passed_as(&POSITIONAL));
        let cut = after.len() < before.len() && !new.takes(ParamKind::VarPositional);
        let positional = before
            .iter()
            .skip(after.len())
            .filter(|p| cut && new.param_named(p.name()).is_none())
            .copied();
        let keywords = old
            .passed_as(&KEYWORD)
            .into_iter()
            .filter(|kw| !new.takes(ParamKind::VarKeyword) && new.param_named(kw.name()).is_none())
            .filter(|kw| {
                self.renamed()
                    .iter()
                    .all(|(old, _)| old.name() != kw.name())
            });
        let catch_alls = [ParamKind::VarPositional, ParamKind::VarKeyword]
            .into_iter()
            .filter(|&kind| !new.takes(kind) && !SymbolPair::swapped_catch_all(old, new, kind))
            .flat_map(|kind| old.passed_as(&[kind]));
        let removed = positional.chain(keywords).chain(catch_alls);
        removed.map(Param::name).collect()
    }

    fn added_required(self) -> Vec<&'a str> {
        let required = |s: &'a Symbol| -> Vec<&'a Param> {
            let found = s.passed_as(&POSITIONAL).into_iter();
            found.filter(|p| !p.is_optional()).collect()
        };
        let (before, after) = (required(self.old), required(self.new));
        let known: Vec<&str> = self.old.params().iter().map(|p| p.name()).collect();
        let extra = after.len() > before.len();
        let positional = after
            .into_iter()
            .find(|p| extra && !known.contains(&p.name()));
        let old_keywords = self.old.passed_as(&KEYWORD);
        let keywords = self.new.passed_as(&KEYWORD).into_iter().filter(|kw| {
            let was_keyword = old_keywords.iter().any(|o| o.name() == kw.name());
            let was_positional = self
                .old
                .passed_as(&POSITIONAL)
                .iter()
                .any(|o| o.name() == kw.name());
            let renamed = self.renamed();
            let replaced = renamed.iter().any(|(_, new)| new.name() == kw.name());
            !kw.is_optional() && !was_keyword && !was_positional && !replaced
        });
        positional
            .into_iter()
            .chain(keywords)
            .map(Param::name)
            .collect()
    }

    fn retyped(self) -> Vec<(&'a str, &'a str, &'a str)> {
        let (old, new) = (self.old, self.new);
        let (before, after) = (old.passed_as(&POSITIONAL), new.passed_as(&POSITIONAL));
        let same_count = before.len() == after.len();
        let by_position = before.into_iter().zip(after).filter(|_| same_count);
        let keywords = old.passed_as(&KEYWORD).into_iter();
        let by_name = keywords.filter_map(|kw| Some((kw, new.param_named(kw.name())?)));
        let pairs = by_position.chain(by_name);
        pairs
            .filter_map(|(o, n)| {
                let (from, to) = (o.type_text()?, n.type_text()?);
                (from != to).then_some((n.name(), from, to))
            })
            .collect()
    }
}
