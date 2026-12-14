//! TypeScript rule tests: parameter defaults.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::ParamKind as ModelParamKind;

#[test]
fn parameter_changed_default_reports_the_old_and_new_default() {
    let call = |default: &str| {
        client(with_default(
            callable(Some("Client"), "send", &[("retries", "number", true)], None),
            default,
        ))
    };
    let findings = run(&ParameterDefaultChanged, &call("1"), &call("2"));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::DefaultChanged);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "send");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Client"));
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("retries"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("1"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("2"));
    assert_eq!(
        findings[0].message,
        "The default of retries in the method send changed from 1 to 2. Calls that omit it behave differently."
    );
}

#[test]
fn parameter_changed_kind_reports_a_fixed_parameter_made_rest() {
    let old = client(callable(
        Some("Client"),
        "send",
        &[("items", "string", false)],
        None,
    ));
    let mut rest = callable(Some("Client"), "send", &[("items", "string", false)], None);
    rest.signature.as_mut().unwrap().params[0].kind = ModelParamKind::Variadic;
    let findings = run(&ParameterKindChanged, &old, &client(rest));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ParameterPassingChanged);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "send");
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("items"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("positional"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("variadic"));
    assert_eq!(
        findings[0].message,
        "The parameter items of the method send is now passed as variadic, not positional. Calls written for the old form can fail."
    );
}
