use super::*;
use crate::ir::rules::core::param::Param as CoreParam;

/// A parameter of the kind, with a default when `optional`.
fn param(kind: &str, optional: bool) -> CoreParam {
    CoreParam::new(0, "p".to_string(), None).with_passing(optional, kind.to_string(), None)
}

#[test]
fn a_plain_parameter_must_be_passed() {
    assert!([param("positional", false)].must_pass(0));
}

#[test]
fn a_parameter_with_a_default_need_not_be_passed() {
    assert!(![param("positional", true)].must_pass(0));
}

#[test]
fn a_variadic_parameter_need_not_be_passed() {
    assert!(![param("variadic", false)].must_pass(0));
}

#[test]
fn a_default_before_a_required_parameter_must_be_passed() {
    let params = [param("positional", true), param("positional", false)];
    assert!(params.must_pass(0));
    assert!(params.must_pass(1));
}

#[test]
fn a_default_before_only_optional_parameters_need_not_be_passed() {
    let params = [param("positional", true), param("variadic", false)];
    assert!(!params.must_pass(0));
}

#[test]
fn a_position_past_the_end_need_not_be_passed() {
    assert!(![param("positional", false)].must_pass(3));
}
