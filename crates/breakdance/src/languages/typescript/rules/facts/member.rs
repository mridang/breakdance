//! What the TypeScript rules ask of one symbol, and of one parameter, beyond what the shared core
//! answers.

use super::group::Group;
use super::type_text::{Aliases, TypeText};
use crate::ir::load::map_modifier;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::{Modifier, Visibility};

/// The TypeScript facts of a symbol. Members are matched by path, `parent.name` with a root
/// member written `.name`, so the parameter list an overload's qualified name carries does not
/// count.
pub(crate) trait Member {
    /// `parent.name`, or `.name` for a root member.
    fn path(&self) -> String;

    /// The qualified name of the container, or the empty string for a root member.
    fn container(&self) -> &str;

    /// The consumer-facing group of the symbol's kind.
    fn group(&self) -> Option<Group>;

    /// Whether the symbol carries the modifier, however the source spelled the keyword.
    fn has(&self, modifier: Modifier) -> bool;

    /// Whether the symbol is marked `optional`. The normalised modifier vocabulary has no word for
    /// it, so the raw keyword is what identifies it.
    fn is_optional(&self) -> bool;

    /// Whether the symbol itself is declared public, whatever its ancestors are.
    fn is_declared_public(&self) -> bool;

    /// Whether the symbol itself is declared protected, so only subclasses reach it.
    fn is_declared_protected(&self) -> bool;

    /// Whether the symbol itself is declared private.
    fn is_declared_private(&self) -> bool;

    /// The visibility as the source wrote it, `unknown` when the tool did not say.
    fn visibility_word(&self) -> &'static str;

    /// A hit at this symbol under its path as a reader sees it: `greet`, `Store.get`.
    fn hit(&self, detail: impl Into<String>) -> Hit;

    /// The definition of the type alias `name` that the importer recorded on this symbol, for the
    /// names its declared types use. None when the symbol does not record it.
    fn alias_text(&self, name: &str) -> Option<String>;

    /// The written default of each type parameter of the generic type alias `name`, by position,
    /// that the importer recorded on this symbol. None when the symbol does not record one.
    fn alias_defaults(&self, name: &str) -> Option<Vec<Option<String>>>;

    /// The type parameters in scope at the member: those of the declaration it sits in, then its
    /// own, each with its name and its written default.
    fn type_scope(&self) -> Vec<(String, Option<String>)>;
}

impl Member for Symbol {
    fn path(&self) -> String {
        format!("{}.{}", self.container(), self.name())
    }

    fn container(&self) -> &str {
        self.parent().unwrap_or("")
    }

    fn group(&self) -> Option<Group> {
        Group::of(self)
    }

    fn has(&self, modifier: Modifier) -> bool {
        self.shape()
            .modifiers()
            .iter()
            .any(|word| map_modifier(word) == Some(modifier))
    }

    fn is_optional(&self) -> bool {
        self.has_modifier("optional")
    }

    fn is_declared_public(&self) -> bool {
        self.visibility() == Some(Visibility::Public)
    }

    fn is_declared_protected(&self) -> bool {
        self.visibility() == Some(Visibility::Protected)
    }

    fn is_declared_private(&self) -> bool {
        self.visibility() == Some(Visibility::Private)
    }

    fn visibility_word(&self) -> &'static str {
        self.visibility().map_or("unknown", Visibility::as_str)
    }

    fn hit(&self, detail: impl Into<String>) -> Hit {
        let path = self.path();
        let shown = path.strip_prefix('.').unwrap_or(&path).to_string();
        Hit::about(self, detail.into()).with_symbol(shown)
    }

    fn alias_text(&self, name: &str) -> Option<String> {
        let text = self.shape().attribute(&format!("ext.type_alias.{name}"))?;
        serde_json::from_str(text).ok()
    }

    fn type_scope(&self) -> Vec<(String, Option<String>)> {
        let text = self.shape().attribute("ext.type_scope");
        text.and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or_default()
    }

    fn alias_defaults(&self, name: &str) -> Option<Vec<Option<String>>> {
        let text = self
            .shape()
            .attribute(&format!("ext.type_alias_defaults.{name}"))?;
        serde_json::from_str(text).ok()
    }
}

/// The TypeScript facts of a parameter: whether it is a rest parameter, and whether a new type
/// widens the old one.
pub(crate) trait Passing {
    /// Whether the parameter is a rest parameter, `...parts`.
    fn is_rest(&self) -> bool;

    /// Whether a caller must pass the parameter: neither optional nor a rest parameter.
    fn is_required(&self) -> bool;

    /// Whether this parameter's type is assignable to the type of `newer`, or becomes it by gaining
    /// optional object members only, so the change widens it, with the type aliases in either type expanded through `aliases`. A parameter without a
    /// type on either side is never widened.
    fn widens_to(&self, newer: &Param, aliases: &dyn Aliases) -> bool;
}

impl Passing for Param {
    fn is_rest(&self) -> bool {
        self.kind() == "variadic"
    }

    fn is_required(&self) -> bool {
        !self.is_optional() && !self.is_rest()
    }

    fn widens_to(&self, newer: &Param, aliases: &dyn Aliases) -> bool {
        match (self.type_text(), newer.type_text()) {
            (Some(old), Some(new)) => {
                let (seen_old, seen_new) = (
                    TypeText::new(aliases.old_side(old)),
                    TypeText::new(aliases.new_side(new)),
                );
                seen_old.assignable_with(&seen_new, aliases)
                    || seen_old.gains_optional_members(&seen_new)
            }
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "member.test.rs"]
mod tests;
