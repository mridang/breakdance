//! TypeScript rule tests: parameter defaults.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::parameter_defaults::*;
use super_ast::model::ParamKind as ModelParamKind;

#[test]
fn parameter_changed_default_reports_the_old_and_new_default() {
    let call = |default: &str| {
        client(with_default(
            callable(Some("Client"), "send", &[("retries", "number", true)], None),
            default,
        ))
    };
    let findings = run(&ParameterChangedDefault, &call("1"), &call("2"));
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "Client.send parameter default changed: retries: 1 -> 2"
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
    let findings = run(&ParameterChangedKind, &old, &client(rest));
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "Client.send parameter items changed kind"
    );
}
