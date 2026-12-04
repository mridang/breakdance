use super::*;

#[test]
fn parameter_kinds_have_their_dump_names() {
    assert_eq!(ParamKind::RequiredNamed.name(), "requiredNamed");
    assert_eq!(ParamKind::OptionalPositional.name(), "optionalPositional");
}

#[test]
fn a_signature_starts_empty() {
    let s = Sig::default();
    assert!(s.params.is_none() && s.roles.is_empty() && !s.flags.is_static);
}
