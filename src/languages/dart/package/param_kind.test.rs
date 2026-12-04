use super::*;

#[test]
fn parameter_kinds_have_their_names() {
    assert_eq!(ParamKind::RequiredNamed.name(), "requiredNamed");
    assert_eq!(ParamKind::OptionalPositional.name(), "optionalPositional");
}
