//! A keyword parameter that was renamed, which is one change and not a removal plus an addition.

use super::change::SymbolPair;
use super::param::Param;

/// The parameter kind of an argument that a caller passes by its name alone.
const KEYWORD: &str = "keyword_only";

impl<'a> SymbolPair<'a> {
    /// Each old keyword parameter that was renamed, with the parameter that replaced it: its name is
    /// gone, and a parameter with a name the old callable did not have sits at its position. Every
    /// call that passes the old name fails, so the rename is reported once and
    /// neither as a removed nor as an added parameter.
    pub(crate) fn renamed_keywords(self) -> Vec<(&'a Param, &'a Param)> {
        self.old
            .params()
            .iter()
            .filter(|old| old.kind() == KEYWORD && self.new.param_named(old.name()).is_none())
            .filter_map(|old| {
                let new = self.new.parameter_at(old.position())?;
                self.old
                    .param_named(new.name())
                    .is_none()
                    .then_some((old, new))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "rename.test.rs"]
mod tests;
