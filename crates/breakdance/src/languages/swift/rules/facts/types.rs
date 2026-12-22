//! What the Swift rules ask of two written types: whether they are the same type under renamed
//! generic parameters, whether a parameter now accepts more, and whether a result is now more
//! specific. DocC writes types as text and gives no type checker, so only the forms the text
//! settles are judged, and every other difference stays a change.

use super::param::{ParamPair, Passing};
use super::spelling::{Aliases, canonical};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::symbol::Symbol;
use std::collections::BTreeSet;
use std::iter::successors;

/// How the written type of a parameter changed, when every call that compiled still compiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shift {
    /// The parameter accepts everything it did, and more: `Int` became `Int?`.
    Widened,
    /// A closure parameter that was not escaping now is. Calls that pass a closure literal still
    /// compile, but a caller's own non-escaping closure can no longer be passed on.
    EscapingAdded,
    /// The change cannot hurt a caller or an implementer: `@escaping` was dropped.
    Compatible,
}

/// The generic parameters that the new symbol renamed, as `(new name, old name)`: the parameters
/// of the symbol and of each type that encloses it, matched by position.
pub(crate) struct Renames(Vec<(String, String)>, (Aliases, Aliases));

/// The non-generic typealiases that a side declares, by their short name.
fn aliases_of(side: &crate::ir::rules::core::side::Side) -> Aliases {
    side.symbols()
        .iter()
        .filter(|s| s.is_kind(crate::ir::vocab::SymbolKind::TypeAlias))
        .filter(|s| s.shape().type_params().is_empty())
        .filter_map(|s| {
            let target = s.type_text()?;
            let name = s.qualified().rsplit('.').next()?;
            Some((name.to_string(), target.to_string()))
        })
        .collect()
}

impl Renames {
    /// The renamed generic parameters of a pair, own and enclosing.
    pub(crate) fn of(change: &Change, pair: SymbolPair<'_>) -> Self {
        let levels = |symbol: &Symbol, side: &crate::ir::rules::core::side::Side| {
            let enclosing = successors(symbol.parent().and_then(|p| side.get(p)), |s| {
                s.parent().and_then(|p| side.get(p))
            });
            std::iter::once(symbol)
                .chain(enclosing)
                .map(|s| {
                    s.shape()
                        .type_params()
                        .iter()
                        .map(|p| p.name().to_string())
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        };
        let (old, new) = (
            levels(pair.old, change.base()),
            levels(pair.new, change.head()),
        );
        let names = old.iter().zip(&new).flat_map(|(was, now)| {
            let same_arity = was.len() == now.len();
            was.iter()
                .zip(now)
                .filter(move |(was, now)| same_arity && was != now)
        });
        let renamed = names.map(|(was, now)| (now.clone(), was.clone())).collect();
        Self(
            renamed,
            (aliases_of(change.base()), aliases_of(change.head())),
        )
    }

    /// The written type with every renamed generic parameter spelled as the old symbol spelled it.
    pub(crate) fn old_spelling(&self, text: &str) -> String {
        if self.0.is_empty() {
            return text.to_string();
        }
        let mut spelled = String::with_capacity(text.len());
        let mut word = String::new();
        let mut previous = ' ';
        let flush = |word: &mut String, previous: char, spelled: &mut String| {
            let renamed = self.0.iter().find(|(now, _)| now == word);
            match renamed {
                Some((_, was)) if previous != '.' => spelled.push_str(was),
                _ => spelled.push_str(word),
            }
            word.clear();
        };
        for c in text.chars() {
            if c.is_alphanumeric() || c == '_' {
                if word.is_empty() {
                    previous = spelled.chars().last().unwrap_or(' ');
                }
                word.push(c);
            } else {
                flush(&mut word, previous, &mut spelled);
                spelled.push(c);
            }
        }
        flush(&mut word, previous, &mut spelled);
        spelled
    }

    /// Whether the two written types are one type, once the renamed parameters are spelled alike.
    pub(crate) fn same(&self, old: &str, new: &str) -> bool {
        old == self.old_spelling(new) || self.old_view(old) == self.new_view(new)
    }

    /// The old written type in one canonical spelling, aliases of the old side expanded.
    pub(crate) fn old_view(&self, text: &str) -> String {
        canonical(text, &self.1.0)
    }

    /// The new written type in the canonical spelling of the old one: renamed generic parameters
    /// spelled as before and aliases of the new side expanded.
    pub(crate) fn new_view(&self, text: &str) -> String {
        canonical(&self.old_spelling(text), &self.1.1)
    }
}

/// Whether two written default values are one value: they differ only by spacing or by one pair
/// of parentheses around the whole expression.
pub(crate) fn same_default(old: &str, new: &str) -> bool {
    fn bare(text: &str) -> String {
        let mut text = text.trim();
        while let Some(inner) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
            let mut depth = 0;
            let balanced = inner.chars().all(|c| {
                depth += i32::from(c == '(') - i32::from(c == ')');
                depth >= 0
            }) && depth == 0;
            if !balanced {
                break;
            }
            text = inner.trim();
        }
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }
    bare(old) == bare(new)
}

/// The text of a type without its escaping attribute, and whether it had one.
fn without_escaping(text: &str) -> (&str, bool) {
    match text.trim().strip_prefix("@escaping") {
        Some(rest) => (rest.trim_start(), true),
        None => (text.trim(), false),
    }
}

/// The text of a type without `any` or `some`.
fn bare(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix("any ")
        .or_else(|| text.strip_prefix("some "))
        .unwrap_or(text)
        .trim()
}

/// The standard-library collection protocols that an `Array<E>` satisfies, as `Name<E>`.
const COLLECTIONS: [&str; 4] = [
    "Sequence",
    "Collection",
    "BidirectionalCollection",
    "RandomAccessCollection",
];

/// How the type of a parameter changed from `old` to `new`, when no call that compiled stops
/// compiling, or none when a caller can be hurt. `siblings` are the other parameter types of the
/// new symbol, and `bounds` its generic parameters with the types they conform to.
pub(crate) fn shift(
    renames: &Renames,
    old: &str,
    new: &str,
    new_symbol: &Symbol,
    new_param: usize,
) -> Option<Shift> {
    let marked = new.trim_start().starts_with("some ") || new.trim_start().starts_with("any ");
    let new = renames.new_view(new);
    let old = renames.old_view(old);
    let (old, old_escaping) = without_escaping(&old);
    let (new_text, new_escaping) = without_escaping(&new);
    if old == new_text {
        return match (old_escaping, new_escaping) {
            (true, false) => Some(Shift::Compatible),
            (false, true) => Some(Shift::EscapingAdded),
            _ => None,
        };
    }
    if old_escaping != new_escaping {
        return None;
    }
    let widened = new_text.strip_suffix('?') == Some(old) && !old.ends_with('?')
        || any_to_generic(old, new_text, new_symbol, new_param, renames)
        || marked && array_to_collection(old, new_text);
    widened.then_some(Shift::Widened)
}

/// How the type of a matched parameter changed, when no call that compiled stops compiling. The
/// renamed generic parameters of the pair are spelled as the old symbol spelled them.
pub(crate) fn shift_of(renames: &Renames, param: ParamPair<'_>) -> Option<Shift> {
    let at = usize::try_from(param.new.position()).unwrap_or(0);
    if renames.same(param.old.written_type(), param.new.written_type())
        || variadic_respelled(renames, param)
    {
        return Some(Shift::Compatible);
    }
    shift(
        renames,
        param.old.written_type(),
        param.new.written_type(),
        param.symbol.new,
        at,
    )
}

/// Whether an array parameter became variadic over its element, or the reverse. DocC writes the
/// variadic `T...` as the element `T`, although the function still receives `[T]`, so the type did
/// not change and the row for the change of passing tells the whole edit.
fn variadic_respelled(renames: &Renames, param: ParamPair<'_>) -> bool {
    let array = |element: &str| format!("[{element}]");
    match (param.old.is_variadic(), param.new.is_variadic()) {
        (false, true) => renames.same(param.old.written_type(), &array(param.new.written_type())),
        (true, false) => renames.same(&array(param.old.written_type()), param.new.written_type()),
        _ => false,
    }
}

/// Whether `any P` (or `P`) became a generic parameter bounded by `P`, used by this parameter
/// alone, so every value that was accepted still is.
fn any_to_generic(old: &str, new: &str, symbol: &Symbol, at: usize, renames: &Renames) -> bool {
    let protocol = bare(old);
    let Some(generic) = symbol
        .shape()
        .type_params()
        .iter()
        .find(|p| renames.old_spelling(p.name()) == new || p.name() == new)
    else {
        return false;
    };
    let others = symbol
        .params()
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != at)
        .any(|(_, p)| mentions(p.written_type(), generic.name()));
    let bounded = generic.bounds().iter().any(|b| bare(b) == protocol);
    bounded
        && !others
        && symbol
            .returns()
            .is_none_or(|r| !mentions(r, generic.name()))
        && !old.ends_with('?')
}

/// Whether the text writes the name as a whole word.
fn mentions(text: &str, name: &str) -> bool {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|word| word == name)
}

/// Whether `[E]` became `some Sequence<E>` or another collection protocol over `E`, which an array
/// still satisfies.
fn array_to_collection(old: &str, new: &str) -> bool {
    let Some(element) = old.strip_prefix('[').and_then(|o| o.strip_suffix(']')) else {
        return false;
    };
    if element.contains(" : ") {
        return false;
    }
    let protocol = bare(new);
    COLLECTIONS
        .iter()
        .any(|name| protocol == format!("{name}<{element}>"))
}

/// Whether a result that was written `old` and is now written `new` can still be used wherever the
/// old one was: the type is the same under renamed generics, is now more specific (`Any` became
/// `Int`, a protocol became a type that conforms to it), or lost its optional mark.
pub(crate) fn narrowed(change: &Change, pair: SymbolPair<'_>, old: &str, new: &str) -> bool {
    let renames = Renames::of(change, pair);
    if renames.same(old, new) {
        return true;
    }
    let (old, new) = (renames.old_view(old), renames.new_view(new));
    let (old, new) = (old.as_str(), new.as_str());
    let optional = |text: &str| text.trim_end().ends_with(['?', '!']);
    let core = |text: &str| bare(text.trim_end().trim_end_matches(['?', '!'])).to_string();
    let (was, now) = (core(old), core(new));
    if was == "Any" && !optional(old) {
        return true;
    }
    if optional(new) && !optional(old) {
        return false;
    }
    if was == now {
        return !old.trim_start().starts_with("some ") || new.trim_start().starts_with("some ");
    }
    let module = pair.new.qualified().split('.').next().unwrap_or("");
    let qualified = |name: &str| format!("{module}.{name}");
    let ancestors: BTreeSet<String> = change.head().ancestors(&qualified(&now));
    ancestors.contains(&qualified(&was))
        || ancestors.contains(&was)
        || ancestors
            .iter()
            .any(|a| a.rsplit('.').next() == Some(was.as_str()) && !was.contains('.'))
}

/// The unit tests of this module.
/// Whether the standard-library protocol `held` refines `wanted`, so a type that meets `held`
/// meets `wanted` too and a bound that falls from `held` to `wanted` only lets more types in.
pub(crate) fn refines(held: &str, wanted: &str) -> bool {
    let bare = |ty: &str| ty.rsplit('.').next().unwrap_or(ty).to_string();
    let (held, wanted) = (bare(held), bare(wanted));
    let above: &[&str] = match held.as_str() {
        "Hashable" | "Comparable" => &["Equatable"],
        "Codable" => &["Encodable", "Decodable"],
        "Error" => &["Sendable"],
        "BidirectionalCollection" | "MutableCollection" | "RangeReplaceableCollection" => {
            &["Collection", "Sequence"]
        }
        "RandomAccessCollection" => &["BidirectionalCollection", "Collection", "Sequence"],
        "Collection" => &["Sequence"],
        "FixedWidthInteger" => &[
            "BinaryInteger",
            "Numeric",
            "Hashable",
            "Equatable",
            "Comparable",
        ],
        "BinaryInteger" => &["Numeric", "Hashable", "Equatable", "Comparable"],
        _ => &[],
    };
    above.contains(&wanted.as_str())
}

#[cfg(test)]
#[path = "types.test.rs"]
mod tests;
