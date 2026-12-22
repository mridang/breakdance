//! The FUNCTION_VALUE_TYPE_CHANGED rule: a public Go function changed a parameter or result type in
//! a way that keeps every call compiling and breaks only the assignment to the old function type.

use super::type_params;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Review rule: a public function has a parameter that accepts every argument the old one did, or
/// a result that assigns to every variable the old one did, though its type is written differently.
///
/// It catches four changes of a plain function, not a method: a channel parameter that became
/// receive-only or send-only (`chan int` to `<-chan int`), a receive-only or send-only channel
/// result that became bidirectional (`<-chan int` to `chan int`), a parameter or result of
/// type `any` that became a type parameter whose constraint is `any` (`Id(v any) any` to
/// `Id[T any](v T) T`), and a parameter whose type became a defined type of the page that is
/// written over the old type (`Sl(v []int)` to `Sl(v Ints)` with `type Ints []int`).
///
/// Example: `Send(c chan int)` became `Send(c <-chan int)`. The rule reports `public
/// example.com/lib.Send changed parameter c: chan int -> <-chan int`.
///
/// It is a review finding and not a breaking one: every call written for the old signature still
/// compiles. Only a function value of the old type, such as the function assigned to a
/// `func(chan int)` variable, no longer fits, which is why golang.org/x/exp/apidiff lists it as
/// incompatible, and a call that infers the new type parameter can type the result differently.
///
/// Exceptions: the reverse changes (`<-chan int` to `chan int` as a parameter, `chan int` to
/// `<-chan int` as a result) break callers and stay with PARAMETER_TYPE_CHANGED and
/// RETURN_TYPE_CHANGED, as does a constraint that is not `any`, and so does every method, because a
/// method can be what makes a type implement an interface.
pub struct FunctionValueTypeChanged;

/// Which way a value of the type travels at a call.
#[derive(Clone, Copy)]
enum Flow {
    /// An argument that the caller passes in.
    Argument,
    /// A result that the caller takes out.
    Result,
}

/// The type text without a leading `...`.
fn element(text: &str) -> &str {
    text.strip_prefix("...").unwrap_or(text)
}

/// Whether both pair sides are plain functions: a method may be what satisfies an interface, and
/// any change of its types can stop that.
fn plain(pair: SymbolPair<'_>) -> bool {
    pair.old.source_kind() == "function" && pair.new.source_kind() == "function"
}

/// Whether the channel text `from` is the channel `to` with its direction narrowed: `chan T` is
/// `<-chan T` and `chan<- T` once its direction is dropped, and the two have the same element.
fn narrowed(from: &str, to: &str) -> bool {
    ["<-chan ", "chan<- "].iter().any(|prefix| {
        to.strip_prefix(prefix)
            .is_some_and(|rest| from == format!("chan {rest}"))
    })
}

/// Whether the text is the type parameter of the new function whose constraint is `any`.
fn open_type_parameter(pair: SymbolPair<'_>, text: &str) -> bool {
    pair.new.shape().type_params().iter().any(|param| {
        let any = |bound: &String| type_params::canonical(bound, &[]) == "any";
        param.name() == text && param.bounds().iter().all(any)
    })
}

/// The type text without whitespace and `;`, so a type written on one line and the same type
/// written over several lines are the same text.
fn compact(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && *c != ';')
        .collect()
}

/// Whether the text names a type the new side declares that has no type parameters and is
/// defined over the old type, as `type Ints []int` is over `[]int`. An argument of the old type
/// is assignable to it, so every call keeps compiling, except one that passes a value of another
/// defined type.
fn defined_over(change: &Change, old: &str, text: &str) -> bool {
    let named = change
        .head()
        .get(text)
        .filter(|named| named.shape().type_params().is_empty() && !named.has_modifier("alias"));
    let raw = named.and_then(|named| named.shape().attribute("ext.underlying"));
    let underlying = raw.and_then(|raw| serde_json::from_str::<String>(raw).ok());
    underlying.is_some_and(|under| compact(&type_params::canonical(&under, &[])) == compact(old))
}

/// Whether a value of the old type is accepted at every use of the new type: an argument of the new
/// type accepts every value the old one did, and a result of the new type assigns to everything
/// the old one did, so calls keep compiling although the function value does not fit.
fn keeps_calls(change: &Change, pair: SymbolPair<'_>, flow: Flow, old: &str, new: &str) -> bool {
    if !plain(pair) {
        return false;
    }
    let (old, new) = (element(old), element(new));
    let canon = |side, symbol, text: &str| {
        let scope = type_params::scope(side, symbol);
        type_params::canonical(text, &scope)
    };
    let before = canon(change.base(), pair.old, old);
    let after = canon(change.head(), pair.new, new);
    let channels = match flow {
        Flow::Argument => narrowed(&before, &after),
        Flow::Result => narrowed(&after, &before),
    };
    let defined = matches!(flow, Flow::Argument) && defined_over(change, &before, &after);
    channels || defined || (before == "any" && open_type_parameter(pair, new))
}

impl FunctionValueTypeChanged {
    /// Whether the parameter change keeps every call compiling.
    pub(crate) fn argument(change: &Change, pair: SymbolPair<'_>, old: &str, new: &str) -> bool {
        keeps_calls(change, pair, Flow::Argument, old, new)
    }

    /// Whether the result change keeps every call compiling.
    pub(crate) fn result(change: &Change, pair: SymbolPair<'_>, old: &str, new: &str) -> bool {
        keeps_calls(change, pair, Flow::Result, old, new)
    }
}

impl Compare for FunctionValueTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "FUNCTION_VALUE_TYPE_CHANGED",
        severity: Severity::Review,
        category: Category::Type,
        codes: &[Code::FunctionTypeChanged],
        message: "public {symbol} changed {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| plain(*pair))
            .flat_map(|pair| {
                let arguments = pair.old.params().iter().filter_map(move |param| {
                    let counterpart = pair.new.parameter_at(param.position())?;
                    let (before, after) = (param.written_type(), counterpart.written_type());
                    (param.kind() == counterpart.kind()
                        && before != after
                        && Self::argument(change, pair, before, after))
                    .then(|| {
                        Hit::about(pair.new, param.change_detail(counterpart))
                            .code(Code::FunctionTypeChanged)
                            .parameter(param.name())
                            .change(before, after)
                    })
                });
                let result = pair
                    .return_transition()
                    .filter(|(before, after)| Self::result(change, pair, before, after));
                let result = result.map(|(before, after)| {
                    Hit::about(pair.new, format!("{before} -> {after}")).change(before, after)
                });
                arguments.chain(result).collect::<Vec<_>>()
            })
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "function_value_type_changed.test.rs"]
mod tests;
