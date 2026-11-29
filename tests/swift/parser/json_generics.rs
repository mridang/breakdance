//! Parser-level Swift tests: symbol-graph and DocC HTML inputs through the public adapter entry points.

use crate::common::*;
use super_ast::model::*;
use super_ast::swift::parser::adapt;

/// `Box<T>` with a member returning `T`, one returning a package type the input leaves
/// out, and one returning `Any` (no precise id in the declaration fragments).
const GENERIC_MEMBER: &str = r#"{"module":{"name":"Demo"},"symbols":[
  {"kind":{"identifier":"swift.struct"},"identifier":{"precise":"s:4Demo3BoxV"},
   "pathComponents":["Box"],"accessLevel":"public",
   "declarationFragments":[{"kind":"keyword","spelling":"struct"},{"kind":"text","spelling":" "},
     {"kind":"identifier","spelling":"Box"}],
   "swiftGenerics":{"parameters":[{"name":"T","index":0,"depth":0}],"constraints":[]}},
  {"kind":{"identifier":"swift.method"},"identifier":{"precise":"s:4Demo3BoxV3get"},
   "pathComponents":["Box","get()"],"accessLevel":"public",
   "declarationFragments":[{"kind":"keyword","spelling":"func"},{"kind":"text","spelling":" "},
     {"kind":"identifier","spelling":"get"},{"kind":"text","spelling":"() -> "},
     {"kind":"typeIdentifier","spelling":"T"}]},
  {"kind":{"identifier":"swift.method"},"identifier":{"precise":"s:4Demo3BoxV4peek"},
   "pathComponents":["Box","peek()"],"accessLevel":"public",
   "declarationFragments":[{"kind":"keyword","spelling":"func"},{"kind":"text","spelling":" "},
     {"kind":"identifier","spelling":"peek"},{"kind":"text","spelling":"() -> "},
     {"kind":"typeIdentifier","spelling":"Missing","preciseIdentifier":"s:4Demo7MissingV"}]},
  {"kind":{"identifier":"swift.method"},"identifier":{"precise":"s:4Demo3BoxV5anyOf"},
   "pathComponents":["Box","anyOf()"],"accessLevel":"public",
   "declarationFragments":[{"kind":"keyword","spelling":"func"},{"kind":"text","spelling":" "},
     {"kind":"identifier","spelling":"anyOf"},{"kind":"text","spelling":"() -> "},
     {"kind":"typeIdentifier","spelling":"Any"}]}
  ],"relationships":[
  {"kind":"memberOf","source":"s:4Demo3BoxV3get","target":"s:4Demo3BoxV"},
  {"kind":"memberOf","source":"s:4Demo3BoxV4peek","target":"s:4Demo3BoxV"},
  {"kind":"memberOf","source":"s:4Demo3BoxV5anyOf","target":"s:4Demo3BoxV"}]}"#;

#[test]
fn generic_parameters_in_scope_are_type_param() {
    let s = adapt(COMPOSE).unwrap();
    let ret = find(&s, "TestcontainersCompose.DockerCompose.use(_:_:)")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!(
        (ret.text.as_str(), ret.origin, ret.target),
        ("T", Origin::TypeParam, None)
    );
    let s = adapt(GENERIC_MEMBER).unwrap();
    let get = find(&s, "Demo.Box.get()")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!((get.origin, get.target), (Origin::TypeParam, None));
}

#[test]
fn package_type_missing_from_input_is_internal_without_target() {
    let s = adapt(GENERIC_MEMBER).unwrap();
    let peek = find(&s, "Demo.Box.peek()")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!(
        (peek.text.as_str(), peek.origin, peek.target),
        ("Missing", Origin::Internal, None)
    );
    let any = find(&s, "Demo.Box.anyOf()")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!(any.origin, Origin::Builtin);
}
