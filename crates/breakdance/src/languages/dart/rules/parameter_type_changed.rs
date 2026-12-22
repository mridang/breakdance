//! The Dart rule that the written type of a parameter of a shared callable changed incompatibly.

use super::prelude::*;

/// A parameter whose written type changes so that old arguments no longer fit. The parameter is
/// matched by name, or by a shared positional slot. A parameter with `dynamic` on either side is
/// not graded.
///
/// Example: `void show(int count)` becomes `void show(String count)`. Callers that pass an `int`
/// stop compiling. A widening such as `int` to `num` is accepted, because old arguments still fit.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged],
        message: "public {symbol} changed the type of parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let dart = DartChange::of(change);
        dart.param_facts(|pair, o, n| {
            let by_name = o.name() == n.name();
            let by_position =
                o.position() == n.position() && o.is_positional() && n.is_positional();
            let (before, after) = (o.written_type(), n.written_type());
            let breaks = TypeChange::new(before, after, dart.hierarchy()).breaks_argument();
            ((by_name || by_position)
                && before != after
                && !DartChange::spelled_alike(change, before, after)
                && breaks)
                .then(|| {
                    Hit::about(pair.new, format!("{}: {before} -> {after}", o.name()))
                        .code(Code::ParameterTypeChanged)
                        .parameter(o.name())
                        .change(before, after)
                })
        })
    }
}
