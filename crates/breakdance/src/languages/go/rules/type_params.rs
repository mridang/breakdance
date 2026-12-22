//! The names of type parameters in Go type text. A type parameter is only a name for the type that
//! is passed, so renaming it changes nothing for a caller: `Map[T, U any](v T) U` and
//! `Map[A, B any](v A) B` are the same function. The rules compare type text after each type
//! parameter is replaced by its position.

use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::type_param::TypeParam;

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

/// The text with each name of `scope` replaced by `$` and its position. A name that follows or
/// precedes a `.` or `/` belongs to a qualified name, not to a type parameter.
pub(crate) fn canonical(text: &str, scope: &[String]) -> String {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::new();
    let mut rest = text;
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
            None => out.push_str(token),
        }
        before = token.chars().last();
        rest = after;
    }
    out
}

/// Whether the type text of the old symbol is the type text of the new symbol once the type
/// parameters of each are replaced by their positions.
pub(crate) fn same(old: (&Side, &Symbol, &str), new: (&Side, &Symbol, &str)) -> bool {
    canonical(old.2, &scope(old.0, old.1)) == canonical(new.2, &scope(new.0, new.1))
}

/// Whether two lists of type parameters are the same once the names are replaced by positions:
/// the same count, and the same bounds and defaults at each position.
pub(crate) fn same_params(old: (&Side, &Symbol), new: (&Side, &Symbol)) -> bool {
    let (before, after) = (old.1.shape().type_params(), new.1.shape().type_params());
    let (old_scope, new_scope) = (scope(old.0, old.1), scope(new.0, new.1));
    let text = |param: &TypeParam, scope: &[String]| {
        let bounds: Vec<String> = param.bounds().iter().map(|b| canonical(b, scope)).collect();
        let default = param.default().map(|d| canonical(d, scope));
        (bounds, default)
    };
    before.len() == after.len()
        && before
            .iter()
            .zip(after)
            .all(|(b, a)| text(b, &old_scope) == text(a, &new_scope))
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "type_params.test.rs"]
mod tests;
