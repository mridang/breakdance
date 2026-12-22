//! What the HTML shows about source compatibility: type parameter names and loosened bounds, the
//! result types a caller can still use, parameter types that accept every old argument, and the
//! methods every class has from `java.lang.Object`.

use super::jdk;
use crate::ir::rules::core::Change;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::type_param::TypeParam;

/// The widening conversions between primitive types (JLS 5.1.2), each as narrow then wide.
const WIDENING: &[(&str, &str)] = &[
    ("byte", "short"),
    ("byte", "int"),
    ("byte", "long"),
    ("byte", "float"),
    ("byte", "double"),
    ("short", "int"),
    ("short", "long"),
    ("short", "float"),
    ("short", "double"),
    ("char", "int"),
    ("char", "long"),
    ("char", "float"),
    ("char", "double"),
    ("int", "long"),
    ("int", "float"),
    ("int", "double"),
    ("long", "float"),
    ("long", "double"),
    ("float", "double"),
];

/// The signatures of the public methods every class, interface and enum has from `Object`, which
/// a type that stops declaring one still has.
const OBJECT_METHODS: [&str; 3] = ["equals(java.lang.Object)", "hashCode()", "toString()"];

/// Whether the member signature is one that `java.lang.Object` gives every type.
pub(crate) fn is_object_method(signature: &str) -> bool {
    OBJECT_METHODS.contains(&signature)
}

/// Whether a primitive type widens to another one.
fn widens(narrow: &str, wide: &str) -> bool {
    WIDENING.contains(&(narrow, wide))
}

/// Whether a parameter of type `wide` accepts every argument that one of type `narrow` accepts:
/// the same type, a primitive that widens, `java.lang.Object` for any reference type, or a
/// supertype that the new side declares.
fn accepts(change: &Change, narrow: &str, wide: &str) -> bool {
    if narrow == wide || widens(narrow, wide) {
        return true;
    }
    let primitive = |t: &str| t.chars().all(|c| c.is_ascii_lowercase()) && !t.contains('.');
    if primitive(narrow) {
        return false;
    }
    wide == "java.lang.Object" || change.head().ancestors(narrow).contains(wide)
}

/// Whether a call written for the removed method still resolves to a method of the same name and
/// number of parameters in the same type on the new side, because each new parameter accepts the
/// old one's argument, or is the old one's type under a renamed type parameter. Such a change
/// breaks binary compatibility only, or nothing at all when only a type parameter was renamed.
pub(crate) fn call_still_resolves(change: &Change, old: &Symbol) -> bool {
    let Some(parent) = old.parent() else {
        return false;
    };
    let before = names(change, old, true);
    change.head().children(parent).into_iter().any(|new| {
        let after = names(change, new, false);
        new.name() == old.name()
            && new.params().len() == old.params().len()
            && new.params().iter().zip(old.params()).all(|(n, o)| {
                // A type parameter renamed in place, such as `<T> f(T)` to `<E> f(E)`, is the
                // same parameter type, provided nothing else about the method changed: no other
                // rule pairs the two signatures, so this row is the only one that could say so.
                (canonical(o.written_type(), &before) == canonical(n.written_type(), &after)
                    && renamed_in_place(old, new, (&before, &after)))
                    || accepts(change, o.written_type(), n.written_type())
            })
    })
}

/// A type parameter name and the token of its position.
type Token = (String, String);

/// Whether the new method is the old one with only its type parameters renamed: the same result
/// type, visibility and modifiers, and type parameters that keep their bounds.
fn renamed_in_place(old: &Symbol, new: &Symbol, (before, after): (&[Token], &[Token])) -> bool {
    let result = |s: &Symbol, names: &[Token]| s.returns().map(|r| canonical(r, names));
    let (own_old, own_new) = (old.shape().type_params(), new.shape().type_params());
    let bounds = |p: &TypeParam, names: &[Token]| {
        p.bounds()
            .iter()
            .map(|b| canonical(b, names))
            .collect::<Vec<_>>()
    };
    result(old, before) == result(new, after)
        && old.visibility_text() == new.visibility_text()
        && old.shape().modifiers() == new.shape().modifiers()
        && own_old.len() == own_new.len()
        && own_old
            .iter()
            .zip(own_new)
            .all(|(o, n)| bounds(o, before) == bounds(n, after))
}

/// The type parameter names of a symbol and of its enclosing type, as the tokens that stand for
/// their positions.
fn names(change: &Change, symbol: &Symbol, old_side: bool) -> Vec<(String, String)> {
    let side = if old_side {
        change.base()
    } else {
        change.head()
    };
    let own = symbol.shape().type_params().iter().enumerate();
    let outer = symbol
        .parent()
        .and_then(|parent| side.get(parent))
        .map(|p| p.shape().type_params().to_vec())
        .unwrap_or_default();
    let outer = outer
        .into_iter()
        .enumerate()
        .map(|(at, p)| (p.name().to_string(), format!("\u{1}o{at}")));
    let own = own.map(|(at, p)| (p.name().to_string(), format!("\u{1}m{at}")));
    outer.chain(own).collect()
}

/// The text with each type parameter name replaced by the token of its position.
fn canonical(text: &str, names: &[Token]) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        match names.iter().find(|(name, _)| name == word) {
            Some((_, token)) => out.push_str(token),
            None => out.push_str(word),
        }
        word.clear();
    };
    for c in text.chars() {
        if c.is_alphanumeric() || c == '_' || c == '$' || c == '.' {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

/// Whether the two texts are the same type once the type parameters of the old and new symbols
/// are renamed to their positions.
pub(crate) fn same_type(change: &Change, pair: SymbolPair<'_>, before: &str, after: &str) -> bool {
    let (old, new) = (
        names(change, pair.old, true),
        names(change, pair.new, false),
    );
    canonical(before, &old) == canonical(after, &new)
}

/// Whether the supertype the old side wrote as `relation type` is still a direct supertype of the
/// new symbol, but with other type arguments: `extends Base<String>` that became
/// `extends Base<Integer>`. Every member the type inherits changes its type then. A supertype
/// whose arguments differ only by a renamed type parameter of the type itself is the same one.
pub(crate) fn supertype_arguments_changed(
    change: &Change,
    pair: SymbolPair<'_>,
    removed: &str,
) -> bool {
    let Some((relation, written)) = removed.split_once(' ') else {
        return false;
    };
    let before = split(written);
    if before.1.is_empty() {
        return false;
    }
    let (old, new) = (
        names(change, pair.old, true),
        names(change, pair.new, false),
    );
    let wanted = canonical(written, &old);
    let found = pair.new.shape().supertypes().iter();
    let mut same_raw = found.filter(|(r, text)| r == relation && split(text).0 == before.0);
    same_raw.any(|(_, text)| canonical(text, &new) != wanted)
}

/// Whether the new result type can be used wherever the old one was: the same type apart from
/// type parameter names, any result where the old method returned nothing, or a type that the new
/// side declares, or the JDK table lists, as a subtype of the old one.
pub(crate) fn return_compatible(
    change: &Change,
    pair: SymbolPair<'_>,
    before: &str,
    after: &str,
) -> bool {
    same_type(change, pair, before, after)
        || before == "void"
        || change.head().ancestors(after).contains(before)
        || is_subtype(change, after, before)
}

/// Whether a result that became another type cannot be told from the page to be a subtype of the
/// old one: both are named class types, the new one is neither declared by the snapshot nor listed
/// in the JDK table, so nothing shows whether the old type is among its supertypes. Callers
/// compiled against the old result break if it is not, and source that uses the result breaks
/// too, so this is left for review and not called breaking.
pub(crate) fn return_unproven(change: &Change, before: &str, after: &str) -> bool {
    let (old, new) = (split(before), split(after));
    if old.0 == new.0 {
        return old.1.len() == new.1.len()
            && old.1.iter().zip(&new.1).all(|(a, b)| {
                a == b
                    || (wildcard(a, "extends") && wildcard(b, "extends") && {
                        let (a, b) = (bound(a), bound(b));
                        is_subtype(change, b, a) || return_unproven(change, a, b)
                    })
            });
    }
    let named = |raw: &str| raw.contains('.') && !raw.ends_with("[]");
    named(old.0)
        && named(new.0)
        && !change.head().declares(new.0)
        && !jdk::knows(new.0)
        && (old.1 == new.1 || old.1.is_empty())
}

/// The raw type of a written type and its type arguments, as `java.util.List` and
/// `["java.lang.String"]` for `java.util.List<java.lang.String>`.
fn split(text: &str) -> (&str, Vec<&str>) {
    let text = text.trim();
    let Some(open) = text.find('<') else {
        return (text, Vec::new());
    };
    let inner = text[open + 1..]
        .strip_suffix('>')
        .unwrap_or(&text[open + 1..]);
    let (mut depth, mut start, mut args) = (0usize, 0usize, Vec::new());
    for (at, c) in inner.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                args.push(inner[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
    }
    args.push(inner[start..].trim());
    (&text[..open], args)
}

/// Whether a type argument is a wildcard with the given bound word, such as `? extends T`.
fn wildcard(argument: &str, word: &str) -> bool {
    argument
        .strip_prefix("? ")
        .is_some_and(|rest| rest.starts_with(&format!("{word} ")))
}

/// The type a wildcard bound names, or the argument itself when it is not a wildcard.
fn bound(argument: &str) -> &str {
    argument
        .strip_prefix("? extends ")
        .or_else(|| argument.strip_prefix("? super "))
        .unwrap_or(argument)
}

/// Whether `sub` is a subtype of `sup`, as far as the snapshot and the JDK table show: the same
/// type, an array of one, a type with the other among its supertypes (with the same type
/// arguments), or the same generic type whose arguments each fit inside the other's wildcards.
fn is_subtype(change: &Change, sub: &str, sup: &str) -> bool {
    if sub == sup {
        return true;
    }
    if let (Some(sub), Some(sup)) = (sub.strip_suffix("[]"), sup.strip_suffix("[]")) {
        return is_subtype(change, sub, sup);
    }
    let (low, high) = (split(sub), split(sup));
    if low.0 == high.0 {
        return low.1.len() == high.1.len()
            && low
                .1
                .iter()
                .zip(&high.1)
                .all(|(a, b)| contained(change, a, b));
    }
    let mut up = jdk::supertypes(low.0);
    for ancestor in change.head().ancestors(low.0) {
        up.extend(jdk::supertypes(split(&ancestor).0));
        up.insert(split(&ancestor).0.to_string());
    }
    up.contains(high.0) && (high.1.is_empty() || low.1 == high.1)
}

/// Whether a type argument fits where `wide` is written: it is the same, `wide` is an unbounded
/// wildcard, or a bounded one whose bound the argument's bound satisfies.
fn contained(change: &Change, narrow: &str, wide: &str) -> bool {
    narrow == wide
        || wide == "?"
        || (wildcard(wide, "extends") && is_subtype(change, bound(narrow), bound(wide)))
        || (wildcard(wide, "super")
            && wildcard(narrow, "super")
            && is_subtype(change, bound(wide), bound(narrow)))
        || (wildcard(wide, "super")
            && !wildcard(narrow, "extends")
            && !wildcard(narrow, "super")
            && narrow != "?"
            && is_subtype(change, bound(wide), narrow))
}

/// Whether the type parameters of the new symbol accept everything the old ones did: the same
/// number of them, in the same order, each with only bounds that one of the old bounds already
/// satisfies, whatever the names. `Comparable<T>` loosened to `Comparable<? super T>` qualifies.
pub(crate) fn generics_loosened(change: &Change, pair: SymbolPair<'_>) -> bool {
    let (old, new) = (
        pair.old.shape().type_params(),
        pair.new.shape().type_params(),
    );
    if old.len() != new.len() {
        return false;
    }
    let (old_names, new_names) = (
        names(change, pair.old, true),
        names(change, pair.new, false),
    );
    old.iter().zip(new).all(|(o, n)| {
        let before: Vec<String> = o
            .bounds()
            .iter()
            .map(|b| canonical(b, &old_names))
            .collect();
        n.bounds().iter().all(|b| {
            let after = canonical(b, &new_names);
            before.iter().any(|bound| is_subtype(change, bound, &after))
        })
    })
}

/// Whether a parameter of the new type accepts every argument the old type accepted: the same
/// type apart from type parameter names, or one whose type arguments are wildcards that contain
/// the old arguments, such as `List<String>` widened to `List<? extends CharSequence>`.
pub(crate) fn parameter_accepts(
    change: &Change,
    pair: SymbolPair<'_>,
    before: &str,
    after: &str,
) -> bool {
    let (old, new) = (
        names(change, pair.old, true),
        names(change, pair.new, false),
    );
    is_subtype(change, &canonical(before, &old), &canonical(after, &new))
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "compat.test.rs"]
mod tests;
