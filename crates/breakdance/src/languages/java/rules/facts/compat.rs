//! What the HTML shows about source compatibility: type parameter names and loosened bounds, the
//! result types a caller can still use, parameter types that accept every old argument, and the
//! methods every class has from `java.lang.Object`.

use crate::ir::rules::core::Change;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::symbol::Symbol;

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
    wide == "java.lang.Object" || change.new().ancestors(narrow).contains(wide)
}

/// Whether a call written for the removed method still resolves to a method of the same name and
/// number of parameters in the same type on the new side, because each new parameter accepts the
/// old one's argument. Such a change breaks binary compatibility only.
pub(crate) fn call_still_resolves(change: &Change, old: &Symbol) -> bool {
    let Some(parent) = old.parent() else {
        return false;
    };
    change.new().children(parent).into_iter().any(|new| {
        new.name() == old.name()
            && new.params().len() == old.params().len()
            && new
                .params()
                .iter()
                .zip(old.params())
                .all(|(n, o)| accepts(change, o.written_type(), n.written_type()))
    })
}

/// The type parameter names of a symbol and of its enclosing type, as the tokens that stand for
/// their positions.
fn names(change: &Change, symbol: &Symbol, old_side: bool) -> Vec<(String, String)> {
    let side = if old_side { change.old() } else { change.new() };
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
fn canonical(text: &str, names: &[(String, String)]) -> String {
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

/// Whether the new result type can be used wherever the old one was: the same type apart from
/// type parameter names, any result where the old method returned nothing, or a type that the new
/// side declares as a subtype of the old one.
pub(crate) fn return_compatible(
    change: &Change,
    pair: SymbolPair<'_>,
    before: &str,
    after: &str,
) -> bool {
    same_type(change, pair, before, after)
        || before == "void"
        || change.new().ancestors(after).contains(before)
}

/// Whether the type parameters of the new symbol accept everything the old ones did: the same
/// number of them, in the same order, each with no bound the old one lacked, whatever the names.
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
        n.bounds()
            .iter()
            .all(|b| before.contains(&canonical(b, &new_names)))
    })
}
