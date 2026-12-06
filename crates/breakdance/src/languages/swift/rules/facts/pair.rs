//! What the Swift rules ask of one public symbol as it was and as it is.

use super::member::Member;
use super::param::ParamPair;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::param::Param;

/// The Swift reading of a symbol paired across the two snapshots. Parameters are matched by
/// position, and by name too when both sides must have the same parameter.
pub(crate) trait SwiftPair<'a> {
    /// Whether the kind changed. A variable that became a constant keeps its meaning for
    /// callers, so that change is not a kind change.
    fn kind_changed(self) -> bool;

    /// The written type of a symbol with no signature as `(old, new)`, when both sides have one
    /// and it changed.
    fn type_change(self) -> Option<(&'a str, &'a str)>;

    /// The raw value as `(old, new)`, when both sides have one and it changed.
    fn raw_value_change(self) -> Option<(&'a str, &'a str)>;

    /// The parameters present on both sides under the same position and name, in old order.
    fn matched_params(self) -> Vec<ParamPair<'a>>;

    /// The old parameters whose position the new side no longer has.
    fn removed_params(self) -> Vec<&'a Param>;

    /// The new parameters whose position the old side did not have.
    fn added_params(self) -> Vec<&'a Param>;
}

impl<'a> SwiftPair<'a> for SymbolPair<'a> {
    fn kind_changed(self) -> bool {
        let (from, to) = (self.old.display_kind(), self.new.display_kind());
        from != to && !(from == "Variable" && to == "Constant")
    }

    fn type_change(self) -> Option<(&'a str, &'a str)> {
        let (from, to) = (self.old.declared_type()?, self.new.declared_type()?);
        (from != to).then_some((from, to))
    }

    fn raw_value_change(self) -> Option<(&'a str, &'a str)> {
        let (from, to) = (self.old.value_text()?, self.new.value_text()?);
        (from != to).then_some((from, to))
    }

    fn matched_params(self) -> Vec<ParamPair<'a>> {
        self.old
            .params()
            .iter()
            .filter_map(|old| {
                let new = self
                    .new
                    .parameter_at(old.position())
                    .filter(|new| new.name() == old.name())?;
                Some(ParamPair {
                    symbol: self,
                    old,
                    new,
                })
            })
            .collect()
    }

    fn removed_params(self) -> Vec<&'a Param> {
        self.old
            .params()
            .iter()
            .filter(|p| self.new.parameter_at(p.position()).is_none())
            .collect()
    }

    fn added_params(self) -> Vec<&'a Param> {
        self.new
            .params()
            .iter()
            .filter(|p| self.old.parameter_at(p.position()).is_none())
            .collect()
    }
}
