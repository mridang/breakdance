//! Whether a written type means the same in two versions of a symbol. Two spellings are the same
//! when they differ only by a type parameter renamed in place, by an elided lifetime that gives the
//! one reference of a plain function the same meaning as the written one, or when an `impl Trait`
//! argument became a named type parameter with the same bounds.

use super::type_params::const_names;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::BTreeSet;

/// The lifetime parameters a symbol declares, each with its quote.
fn lifetimes(symbol: &Symbol) -> Vec<&str> {
    symbol
        .shape()
        .type_params()
        .iter()
        .map(|p| p.name())
        .filter(|name| name.starts_with('\''))
        .collect()
}

/// The type parameters of a symbol that are not lifetimes, in position order.
pub(crate) fn type_names(symbol: &Symbol) -> Vec<&str> {
    symbol
        .shape()
        .type_params()
        .iter()
        .map(|p| p.name())
        .filter(|name| !name.starts_with('\''))
        .collect()
}

/// Whether lifetime elision gives a plain function the same lifetimes as its written ones: it is
/// not a method, it takes exactly one reference, and it declares at most one lifetime. A method
/// elides to `&self` instead, so it is left out.
pub(crate) fn elision_applies(symbol: &Symbol) -> bool {
    if symbol.source_kind() != "function" {
        return false;
    }
    let refs: usize = symbol
        .params()
        .iter()
        .map(|p| p.written_type().matches('&').count())
        .sum();
    refs == 1 && lifetimes(symbol).len() <= 1
}

/// Whether the written type `before` of the old symbol and `after` of the new one mean the same.
pub(crate) fn same_written(old: &Symbol, new: &Symbol, before: &str, after: &str) -> bool {
    if before == after {
        return true;
    }
    if impl_argument_named(new, before, after) {
        return true;
    }
    let renamed = renamed(old, new, before);
    let (before, after) = if elision_applies(old) && elision_applies(new) {
        (
            elided(&renamed, &lifetimes(old)),
            elided(after, &lifetimes(new)),
        )
    } else {
        (renamed, after.to_string())
    };
    before == after
}

/// The text with each type parameter of the old symbol renamed to the one at its position in the
/// new symbol, when both declare the same number of them.
fn renamed(old: &Symbol, new: &Symbol, text: &str) -> String {
    let (from, to) = (type_names(old), type_names(new));
    if from.len() != to.len() {
        return text.to_string();
    }
    let pairs: Vec<(&str, &str)> = from.into_iter().zip(to).collect();
    replace_words(text, &pairs)
}

/// The text with every whole identifier that a pair names replaced by the pair's other name.
fn replace_words(text: &str, pairs: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if word.is_empty() {
            return;
        }
        match pairs.iter().find(|(from, _)| from == word) {
            Some((_, to)) => out.push_str(to),
            None => out.push_str(word),
        }
        word.clear();
    };
    for c in text.chars() {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

/// The text with the named lifetimes of a reference dropped, so `&'a str` reads as `&str`.
fn elided(text: &str, named: &[&str]) -> String {
    named.iter().fold(text.to_string(), |text, lifetime| {
        text.replace(&format!("&{lifetime} "), "&")
    })
}

/// Whether a member's type is the same in both versions. A member of a generic type may name a const
/// parameter that takes a default, so the bare name stands for the default: `[u8; N]` with `N = 4`
/// is `[u8; 4]`.
pub(crate) fn same_under_defaults(
    container: Option<&Symbol>,
    old_text: &str,
    new_text: &str,
) -> bool {
    if old_text == new_text {
        return true;
    }
    container.is_some_and(|c| with_const_defaults(c, new_text) == old_text)
}

/// The text with each const parameter of the container that has a default replaced by the default.
fn with_const_defaults(container: &Symbol, text: &str) -> String {
    let consts = const_names(container);
    let pairs: Vec<(&str, &str)> = container
        .shape()
        .type_params()
        .iter()
        .filter(|p| consts.contains(p.name()))
        .filter_map(|p| Some((p.name(), p.default()?)))
        .collect();
    replace_words(text, &pairs)
}

/// Whether an argument of type `before` widened to `after` takes every value it took before. Only a
/// few std types are known to implement a bound, so a widening is the same only for those: `&str`
/// and `String` against `AsRef<str>`, `Into<String>` and `Display`.
pub(crate) fn widened_argument(before: &str, after: &str) -> bool {
    let Some(bounds) = after.strip_prefix("impl ") else {
        return false;
    };
    let known: &[&str] = match before {
        "&str" | "String" => &["AsRef<str>", "Into<String>", "Display"],
        _ => &[],
    };
    let bounds = bounds_of(bounds);
    !bounds.is_empty() && bounds.iter().all(|b| known.contains(&b.as_str()))
}

/// Whether `before` is an `impl Trait` argument and `after` names a type parameter of the new
/// symbol with the same bounds. Callers could not name the `impl` argument, so the named form
/// adds nothing they must write.
fn impl_argument_named(new: &Symbol, before: &str, after: &str) -> bool {
    let Some(bounds) = before.strip_prefix("impl ") else {
        return false;
    };
    let param = new
        .shape()
        .type_params()
        .iter()
        .find(|p| p.name() == after && !p.name().starts_with('\''));
    param.is_some_and(|p| bounds_of(bounds) == sorted(p.bounds()))
}

/// The bounds written with `+`, sorted, so two lists compare the same in any order.
fn bounds_of(text: &str) -> Vec<String> {
    let set: BTreeSet<String> = text
        .split(" + ")
        .map(|bound| bound.trim().to_string())
        .collect();
    set.into_iter().collect()
}

/// The bounds as a sorted list.
fn sorted(bounds: &[String]) -> Vec<String> {
    let set: BTreeSet<String> = bounds.iter().cloned().collect();
    set.into_iter().collect()
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "equivalence.test.rs"]
mod tests;
