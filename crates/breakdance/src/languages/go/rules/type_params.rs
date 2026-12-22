//! The names of type parameters in Go type text. A type parameter is only a name for the type that
//! is passed, so renaming it changes nothing for a caller: `Map[T, U any](v T) U` and
//! `Map[A, B any](v A) B` are the same function. The rules compare type text after each type
//! parameter is replaced by its position.

use super::interface_type_set_narrowed;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::type_param::TypeParam;
use crate::languages::go::decl::Code;
use crate::languages::go::fold;
use std::collections::BTreeSet;

/// The names of the type parameters in scope of a symbol, in position order: its own, then those
/// its receiver names, or else those of the type that holds it, as a field's do.
pub(crate) fn scope(side: &Side, symbol: &Symbol) -> Vec<String> {
    let shape = symbol.shape();
    let own = shape.type_params().iter().map(|p| p.name().to_string());
    let receiver = shape
        .attribute("ext.receiver")
        .or_else(|| shape.attribute("ext.recv"));
    let inherited = match receiver {
        Some(text) => arguments(text),
        None => side
            .parent_of(symbol)
            .map(|parent| {
                let params = parent.shape().type_params();
                params.iter().map(|p| p.name().to_string()).collect()
            })
            .unwrap_or_default(),
    };
    own.chain(inherited).collect()
}

/// The names a receiver such as `*ex.com/m/p.Ring[E]` gives its type's parameters.
fn arguments(receiver: &str) -> Vec<String> {
    let Some(open) = receiver.find('[') else {
        return vec![];
    };
    let inner = &receiver[open + 1..];
    let inner = inner.rfind(']').map_or(inner, |close| &inner[..close]);
    let names = inner.split(',');
    let names = names.filter_map(|arg| arg.split_whitespace().next());
    names.map(String::from).collect()
}

/// The name `byte` and `rune` stand for: each is another name of the type, not a type of its own.
fn predeclared_alias(name: &str) -> Option<&'static str> {
    match name {
        "byte" => Some("uint8"),
        "rune" => Some("int32"),
        _ => None,
    }
}

/// The text with each name of `scope` replaced by `$` and its position, and with each spelling of
/// one type written the same way: `interface{}` is `any`, `byte` is `uint8` and `rune` is `int32`.
/// A name that follows or precedes a `.` or `/` belongs to a qualified name, not to a type
/// parameter.
pub(crate) fn canonical(text: &str, scope: &[String]) -> String {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let text = text
        .replace("interface{}", "any")
        .replace("interface {}", "any");
    let mut out = String::new();
    let mut rest = text.as_str();
    let mut before = None;
    while let Some(first) = rest.chars().next() {
        if !word(first) {
            out.push(first);
            before = Some(first);
            rest = &rest[first.len_utf8()..];
            continue;
        }
        let end = rest.find(|c: char| !word(c)).unwrap_or(rest.len());
        let (token, after) = rest.split_at(end);
        let qualified = matches!(before, Some('.' | '/')) || after.starts_with(['.', '/']);
        let position = scope.iter().position(|name| name == token);
        match position.filter(|_| !qualified) {
            Some(at) => out.push_str(&format!("${at}")),
            None => match predeclared_alias(token).filter(|_| !qualified) {
                Some(same) => out.push_str(same),
                None => out.push_str(token),
            },
        }
        before = token.chars().last();
        rest = after;
    }
    out
}

/// The value of the constant a name stands for when it is a decimal integer, as it is where it
/// gives an array length.
fn length_of(symbol: &Symbol) -> Option<&str> {
    symbol
        .is_constant()
        .then(|| symbol.value())
        .flatten()
        .filter(|value| !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()))
}

/// The text with each name of an alias the side declares replaced by the type it stands for, and
/// each name of an integer constant that gives an array length replaced by its value. An alias is
/// another name of its type, so `type IntAlias = int` makes `IntAlias` and `int` one type, and
/// `[Three]int` is `[3]int` when `Three` is `3`. A generic alias is left as written, since its
/// type depends on the arguments.
fn unaliased(side: &Side, text: &str) -> String {
    let name = |c: char| c.is_alphanumeric() || "_./-".contains(c);
    let mut out = String::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let end = match name(first) {
            true => rest.find(|c: char| !name(c)).unwrap_or(rest.len()),
            false => first.len_utf8(),
        };
        let (token, after) = rest.split_at(end);
        let symbol = side.get(token);
        let length = out.ends_with('[') && after.starts_with(']');
        let target = match length {
            true => symbol.and_then(length_of),
            false => symbol
                .filter(|symbol| {
                    symbol.has_modifier("alias") && symbol.shape().type_params().is_empty()
                })
                .map(|symbol| symbol.written_type())
                .filter(|target| !target.is_empty()),
        };
        out.push_str(target.unwrap_or(token));
        rest = after;
    }
    out
}

/// The text with each array length written as an integer constant expression replaced by its
/// value, so `[2 * 2]int` is `[4]int`. A bracket that holds anything else stays as written.
fn folded_lengths(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let inner = Code(rest)
            .close(open)
            .map(|close| (&rest[open + 1..close], close));
        let folded = inner.and_then(|(inner, close)| Some((fold::integer(inner)?, close)));
        let (value, resume) = folded.unwrap_or_else(|| (String::new(), open + 1));
        out.push_str(&rest[..=open]);
        out.push_str(&value);
        rest = &rest[resume..];
    }
    out + rest
}

/// Whether the type text of the old symbol is the type text of the new symbol once the aliases are
/// followed, the array lengths are folded and the type parameters of each are replaced by their
/// positions.
pub(crate) fn same(old: (&Side, &Symbol, &str), new: (&Side, &Symbol, &str)) -> bool {
    let canon = |(side, symbol, text): (&Side, &Symbol, &str)| {
        canonical(
            &folded_lengths(&unaliased(side, text)),
            &scope(side, symbol),
        )
    };
    canon(old) == canon(new)
}

/// The terms an inline interface holds when it holds nothing but one line of terms or embedded
/// types, so `interface{ comparable }` is `comparable`. None for text that is not such an
/// interface, such as one with a method or with more than one line.
fn inline_terms(bound: &str) -> Option<&str> {
    let body = bound.trim().strip_prefix("interface")?.trim_start();
    let inner = body.strip_prefix('{')?.strip_suffix('}')?.trim();
    let one_line = !inner.contains([';', '\n', '(', '{', '}']);
    (!inner.is_empty() && one_line).then_some(inner)
}

/// The terms of a bound, each written canonically. A bound that names an interface of the side
/// with nothing but one union of terms stands for those terms, since a constraint is its type set:
/// `T Either` with `type Either interface{ int | string }` is `T int | string`. The terms are a
/// union, so their order and repeats do not matter.
fn terms(side: &Side, bound: &str, scope: &[String]) -> BTreeSet<String> {
    let written = |text: &str| canonical(text.trim(), scope);
    if let Some(inline) = inline_terms(bound) {
        return inline.split('|').map(written).collect();
    }
    let named = side.get(bound).filter(|symbol| {
        symbol.is_interface()
            && symbol.shape().supertype_names().is_empty()
            && side.methods_of(symbol.qualified()).is_none()
    });
    let set = named.map(interface_type_set_narrowed::text);
    let set = set.filter(|set| !set.is_empty() && !set.contains(" ; "));
    match set {
        Some(set) => set.split('|').map(written).collect(),
        None => BTreeSet::from([written(bound)]),
    }
}

/// Whether two lists of type parameters are the same once the names are replaced by positions:
/// the same count, and the same bounds and defaults at each position.
pub(crate) fn same_params(old: (&Side, &Symbol), new: (&Side, &Symbol)) -> bool {
    let (before, after) = (old.1.shape().type_params(), new.1.shape().type_params());
    let (old_scope, new_scope) = (scope(old.0, old.1), scope(new.0, new.1));
    let text = |side: &Side, param: &TypeParam, scope: &[String]| {
        let bounds: BTreeSet<String> = param
            .bounds()
            .iter()
            .flat_map(|bound| terms(side, bound, scope))
            .collect();
        let default = param.default().map(|d| canonical(d, scope));
        (bounds, default)
    };
    before.len() == after.len()
        && before
            .iter()
            .zip(after)
            .all(|(b, a)| text(old.0, b, &old_scope) == text(new.0, a, &new_scope))
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "type_params.test.rs"]
mod tests;
