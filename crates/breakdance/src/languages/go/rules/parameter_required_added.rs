//! The PARAMETER_REQUIRED_ADDED rule: a public Go function or method gained a required parameter.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// Breaking rule: a public function or method has more parameters in the new snapshot.
///
/// It catches a public function or method whose new parameter list is longer than the old one.
/// Go has no optional parameters, so every added parameter is required. The report lists the
/// parameters that were added at the end.
///
/// Example: `Dial(addr string)` became `Dial(addr string, timeout int)`. The rule reports
/// `public example.com/lib.Dial added required parameter timeout: int`.
///
/// It breaks users because every existing call passes too few arguments and stops compiling.
///
/// Exceptions: a symbol that is not a function or method is ignored, a function whose parameter
/// count is unchanged is not reported, and a variadic parameter that is the only one added to a
/// function is left to PARAMETER_VARIADIC_ADDED, since a call may pass no argument for it. On an
/// interface method it stays here, because every implementation must take it.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "public {symbol} added required parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| {
                pair.new.is_function_or_method() && !Self::required(change, pair).is_empty()
            })
            .map(|pair| {
                let from = pair.old.params().len();
                let detail = pair.new.describe_params_from(from);
                let added = Self::required(change, &pair)
                    .iter()
                    .map(|param| param.name())
                    .collect::<Vec<_>>()
                    .join(", ");
                Hit::about(pair.new, detail).parameter(added)
            })
            .collect()
    }
}

impl ParameterRequiredAdded {
    /// The parameters the new symbol added past the old one's count. A variadic parameter alone at
    /// the end of a function is left out, since a call may pass nothing for it; an interface
    /// method keeps it, because every implementation must take it.
    fn required<'a>(change: &Change, pair: &SymbolPair<'a>) -> &'a [Param] {
        let added = pair
            .new
            .params()
            .get(pair.old.params().len()..)
            .unwrap_or(&[]);
        match added {
            [only] if only.kind() == "variadic" && !in_interface(change, pair.new) => &[],
            _ => added,
        }
    }
}

/// Whether the symbol is a method of an interface in the new snapshot.
pub(crate) fn in_interface(change: &Change, symbol: &Symbol) -> bool {
    let parent = symbol.parent().and_then(|parent| change.head().get(parent));
    parent.is_some_and(|parent| parent.is_interface())
}
