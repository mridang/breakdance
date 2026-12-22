//! Whether a written type means the same in two versions of a symbol. Two spellings are the same
//! when they differ only by a type parameter renamed in place, by an elided lifetime that gives the
//! one reference of a plain function the same meaning as the written one, or when an `impl Trait`
//! argument became a named type parameter with the same bounds.

use super::type_params::const_names;
use crate::ir::rules::core::change::Change;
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
    let (before, after) = (
        without_default_static(before),
        without_default_static(after),
    );
    let (before, after) = (before.as_str(), after.as_str());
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

/// The owning pointers whose trait object is `'static` unless a bound says otherwise.
const OWNING_POINTERS: [&str; 3] = ["Box<dyn ", "Rc<dyn ", "Arc<dyn "];

/// The text with the `'static` bound of every owned trait object left out, since a `Box`, `Rc` or
/// `Arc` of a `dyn` type is `'static` when no bound is written: `Box<dyn Fn() + 'static>` is
/// `Box<dyn Fn()>`.
fn without_default_static(text: &str) -> String {
    let opening = OWNING_POINTERS
        .iter()
        .filter_map(|pointer| text.find(pointer).map(|at| at + pointer.len()))
        .min();
    let Some(opening) = opening else {
        return text.to_string();
    };
    let (head, rest) = text.split_at(opening);
    let closing = closing_bracket(rest).unwrap_or(rest.len());
    let (object, tail) = rest.split_at(closing);
    format!(
        "{head}{}{}",
        without_default_static(object).replace(" + 'static", ""),
        without_default_static(tail)
    )
}

/// The position of the `>` that closes the angle bracket the text is inside of. The `>` of a `->`
/// is part of an arrow and closes nothing.
fn closing_bracket(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    (0..bytes.len())
        .scan(0usize, |depth, at| {
            let arrow = at > 0 && bytes[at - 1] == b'-';
            match bytes[at] {
                b'<' => *depth += 1,
                b'>' if !arrow && *depth == 0 => return Some(Some(at)),
                b'>' if !arrow => *depth -= 1,
                _ => {}
            }
            Some(None)
        })
        .flatten()
        .next()
}

/// The text with the written `'static` of every reference left out, since a reference in a constant
/// or a static is `'static` whether it is written or not: `&'static str` is `&str`.
fn without_static_reference(text: &str) -> String {
    text.replace("&'static ", "&")
}

/// Whether the written type `before` of the old symbol and `after` of the new one mean the same
/// once `Self` is read as the type that owns each symbol. Inside a trait `Self` is the implementing
/// type, so callers use this only for symbols that are not items of a trait.
pub(crate) fn same_with_owner(old: &Symbol, new: &Symbol, before: &str, after: &str) -> bool {
    same_written(
        old,
        new,
        &owner_named(old, before),
        &owner_named(new, after),
    )
}

/// The text with the word `Self` replaced by the name of the type that owns the symbol, so a
/// method that returns `Self` reads the same as one that returns the type by name. A symbol with
/// no owner keeps its text.
pub(crate) fn owner_named(symbol: &Symbol, text: &str) -> String {
    match symbol.parent().and_then(|owner| owner.rsplit("::").next()) {
        Some(owner) => replace_words(text, &[("Self", owner)]),
        None => text.to_string(),
    }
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

/// Whether a member's type is the same in both versions when the container may also have renamed
/// its type parameters in place: `GS<T>(pub T)` that became `GS<U>(pub U)` keeps the same field
/// type, and so does a member that only names a defaulted const parameter.
pub(crate) fn same_member_type(
    old_container: Option<&Symbol>,
    new_container: Option<&Symbol>,
    old_text: &str,
    new_text: &str,
) -> bool {
    let (old_text, new_text) = (
        &without_static_reference(old_text),
        &without_static_reference(new_text),
    );
    if same_under_defaults(new_container, old_text, new_text) {
        return true;
    }
    match (old_container, new_container) {
        (Some(old), Some(new)) => {
            same_under_defaults(Some(new), &renamed(old, new, old_text), new_text)
        }
        _ => false,
    }
}

/// Whether the old written type names a type parameter that the new symbol no longer declares and
/// that no rename in place explains, as `Vec<T>` does once `AP<T>` has become `AP`. The change of
/// the parameters is reported for such a symbol, and the type only differs because of it.
pub(crate) fn names_dropped_parameter(old: &Symbol, new: &Symbol, old_text: &str) -> bool {
    let (before, after) = (type_names(old), type_names(new));
    if after.len() >= before.len() {
        return false;
    }
    old_text
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|word| before.contains(&word) && !after.contains(&word))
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

/// Whether a concrete parameter type became `impl Trait`. The new parameter may still take every
/// value the old type took, but the pages do not show which traits a type implements, so that
/// cannot be proved, and a call that infers its argument from the parameter can stop compiling.
/// A generic parameter of the function is not a concrete type, and an `Item` that differs from the
/// element of the old type shows the old values are refused.
pub(crate) fn generalized_to_impl(function: &Symbol, before: &str, after: &str) -> bool {
    let generic = function
        .shape()
        .type_params()
        .iter()
        .any(|param| param.name() == before);
    after.starts_with("impl ")
        && !before.starts_with("impl ")
        && !generic
        && item_of(after)
            .zip(element_of(before))
            .is_none_or(|(item, element)| item == element)
}

/// The `Item` an `impl` bound asks for, as `u8` in `impl IntoIterator<Item = u8> + Send`.
fn item_of(bound: &str) -> Option<&str> {
    let (_, rest) = bound.split_once("Item = ")?;
    let mut depth = 0_usize;
    let end = rest.char_indices().find(|&(_, c)| {
        let closes = depth == 0 && matches!(c, ',' | '>');
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        closes
    });
    end.map(|(at, _)| &rest[..at])
}

/// The element an owned standard collection yields when it is iterated by value. Any other type,
/// a reference or a trait object included, can yield something else than its type argument.
fn element_of(written: &str) -> Option<&str> {
    const OWNED: &[&str] = &[
        "Vec",
        "VecDeque",
        "LinkedList",
        "HashSet",
        "BTreeSet",
        "BinaryHeap",
        "Option",
    ];
    let (head, rest) = written.split_once('<')?;
    OWNED.contains(&head).then(|| rest.strip_suffix('>'))?
}

/// Whether the symbol is an item of a trait. Other crates implement a trait's items, so an
/// implementation must keep the written parameters and result: loosening them breaks it.
pub(crate) fn implementable(change: &Change, symbol: &Symbol) -> bool {
    change
        .head()
        .parent_of(symbol)
        .is_some_and(|owner| owner.source_kind() == "trait")
}

/// Whether a parameter of type `before` that became `after` still takes every argument it took.
/// A `&mut` argument coerces to the shared reference, a value that is `Send` or `Sync` is accepted
/// where the bound was dropped, and a `'static` reference is accepted where any lifetime now is.
pub(crate) fn relaxed_argument(before: &str, after: &str) -> bool {
    shared_for_mut(before, after)
        || gained_auto_traits(after, before)
        || becomes_static(after, before)
}

/// Whether a `&mut` reference became the shared reference to the same type, as `&mut u32` became
/// `&u32`. Only the outermost reference is looked at, since a `&mut` inside another type does not
/// coerce.
fn shared_for_mut(before: &str, after: &str) -> bool {
    let Some(rest) = before.strip_prefix('&') else {
        return false;
    };
    let (lifetime, rest) = match rest.strip_prefix('\'') {
        Some(named) => match named.split_once(' ') {
            Some((name, tail)) => (format!("'{name} "), tail),
            None => return false,
        },
        None => (String::new(), rest),
    };
    rest.strip_prefix("mut ")
        .is_some_and(|inner| after == format!("&{lifetime}{inner}"))
}

/// Whether `after` is `before` with only `Send` or `Sync` bounds added. Every value of the old type
/// satisfies the new one, so a result may gain them, and an argument may lose them.
pub(crate) fn gained_auto_traits(before: &str, after: &str) -> bool {
    let without = ["Send", "Sync"]
        .iter()
        .fold(after.to_string(), |text, auto| {
            text.replace(&format!(" + {auto}"), "")
        });
    without == before && after != before
}

/// Whether `after` is `before` with some lifetimes made `'static`, such as `&'a str` that became
/// `&'static str`. A reference that lives forever is a valid reference of any shorter life.
pub(crate) fn becomes_static(before: &str, after: &str) -> bool {
    let ((shape, from), (other, to)) = (lifetime_slots(before), lifetime_slots(after));
    shape == other
        && from.len() == to.len()
        && from != to
        && from
            .iter()
            .zip(&to)
            .all(|(a, b)| a == b || (a != "'static" && b == "'static"))
}

/// The text with each lifetime replaced by `'_`, and the lifetimes it named in order. A reference
/// with no written lifetime counts as `'_`, which is how it elides.
fn lifetime_slots(text: &str) -> (String, Vec<String>) {
    let (mut shape, mut slots) = (String::new(), Vec::new());
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        let next = chars.get(at + 1).copied();
        if chars[at] == '&' && next != Some('\'') {
            shape.push_str("&'_ ");
            slots.push("'_".to_string());
            at += 1;
        } else if chars[at] == '&' || (chars[at] == '\'' && next.is_some_and(is_word)) {
            let start = at + usize::from(chars[at] == '&');
            let end = (start + 1..=chars.len())
                .find(|&i| chars.get(i).is_none_or(|c| !is_word(*c)))
                .unwrap_or(chars.len());
            slots.push(chars[start..end].iter().collect());
            shape.push_str(if chars[at] == '&' { "&'_" } else { "'_" });
            at = end;
        } else {
            shape.push(chars[at]);
            at += 1;
        }
    }
    (shape, slots)
}

/// Whether the character can be part of a lifetime name.
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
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
