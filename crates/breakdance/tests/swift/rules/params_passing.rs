//! The passing rules: a parameter changes how it is passed, by value kind or by reference.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::ParamKind;

const INIT: &str = "DemoLib.Client.init(transport:)";

#[test]
fn a_parameter_whose_kind_changes_gives_one_finding_with_both_kinds() {
    let old = base();
    let mut new = base();
    sym(&mut new, INIT).signature.as_mut().unwrap().params[0].kind = ParamKind::PositionalOnly;
    let finding = only(run("PARAMETER_KIND_CHANGED", &old, &new));
    assert_eq!(finding.facts.code, Code::ParameterPassingChanged);
    assert_eq!(finding.facts.kind, "constructor");
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("keyword_only"));
    assert_eq!(finding.facts.after.as_deref(), Some("positional_only"));
}

#[test]
fn a_parameter_that_becomes_inout_gives_one_finding_with_both_passings() {
    let old = base();
    let mut new = base();
    sym(&mut new, INIT).signature.as_mut().unwrap().params[0].kind = ParamKind::ByRef;
    let finding = only(run("PARAMETER_REFERENCE_CHANGED", &old, &new));
    assert_eq!(finding.facts.code, Code::ParameterPassingChanged);
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("value"));
    assert_eq!(finding.facts.after.as_deref(), Some("inout"));
}

/// The base fixture with one parameter of `INIT` passed as `kind` and written as `text`.
fn typed(kind: ParamKind, text: &str) -> breakdance::model::Snapshot {
    let mut snap = base();
    let param = &mut sym(&mut snap, INIT).signature.as_mut().unwrap().params[0];
    param.kind = kind;
    param.ty = Some(ty(text));
    snap
}

#[test]
fn a_variadic_respelling_of_an_array_is_not_a_type_change() {
    use ParamKind::{Positional, Variadic};
    let cases = [
        (typed(Positional, "[Int]"), typed(Variadic, "Int")),
        (typed(Positional, "Array<Int>"), typed(Variadic, "Int")),
        (typed(Variadic, "Int"), typed(Positional, "[Int]")),
    ];
    for (old, new) in cases {
        assert!(run("PARAMETER_TYPE_CHANGED", &old, &new).is_empty());
        assert_eq!(run("PARAMETER_KIND_CHANGED", &old, &new).len(), 1);
    }
}

#[test]
fn a_variadic_of_another_element_is_still_a_type_change() {
    let old = typed(ParamKind::Positional, "[Int]");
    let new = typed(ParamKind::Variadic, "String");
    assert_eq!(run("PARAMETER_TYPE_CHANGED", &old, &new).len(), 1);
}
