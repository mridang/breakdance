use super::*;
use crate::dart::html::entries::entry;
use crate::dart::html::sig::ParamKind;

#[test]
fn a_member_is_written_from_its_typed_fields() {
    let mut e = entry("method", "m");
    e.docs = Some("Does m.".into());
    e.labels = vec!["protected".into()];
    e.sig.deprecated = true;
    e.sig.flags.is_static = true;
    e.sig.returns = Some("int".into());
    e.sig.params = Some(vec![Param {
        name: "x".into(),
        kind: ParamKind::OptionalNamed,
        ty: Some("int".into()),
        default: Some("1".into()),
    }]);
    let o = render(&e);
    assert_eq!(o["doc"], "Does m.");
    assert_eq!(o["annotations"][0], "protected");
    assert_eq!(o["deprecated"], true);
    assert_eq!(o["static"], true);
    assert_eq!(o["returnType"], "int");
    assert_eq!(o["parameters"][0]["kind"], "optionalNamed");
    assert_eq!(o["parameters"][0]["default"], "1");
}

#[test]
fn an_empty_member_has_only_its_name() {
    let o = render(&entry("field", "f"));
    assert_eq!(o.len(), 1);
}

#[test]
fn a_factory_constructor_says_so() {
    let mut e = entry("constructor", "c");
    e.sig.ctor = Some(Ctor::Factory);
    assert_eq!(render(&e)["ctorKind"], "factory");
}
