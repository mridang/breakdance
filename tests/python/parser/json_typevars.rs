//! Type variables in scope become type parameters, not external types.

use crate::common::*;
use super_ast::model::*;
use super_ast::python::parser::adapt;

#[test]
fn type_variables_in_scope_are_type_params() {
    let json = r#"{"pkg":{"kind":"module","name":"pkg","exports":null,"imports":{},"members":{
            "T":{"kind":"attribute","name":"T","annotation":null,
                 "value":{"cls":"ExprCall","function":{"cls":"ExprName","name":"TypeVar"},"arguments":["'T'"]}},
            "ident":{"kind":"function","name":"ident","returns":{"cls":"ExprSubscript",
                 "left":{"cls":"ExprName","name":"list"},"slice":{"cls":"ExprName","name":"T"}},
                 "parameters":[{"name":"x","kind":"positional or keyword","default":null,
                 "annotation":{"cls":"ExprName","name":"T"}}],"decorators":[]},
            "Box":{"kind":"class","name":"Box","bases":[],"decorators":[],
                 "type_parameters":[{"name":"U","kind":"type-parameter","bound":null,"constraints":null,"default":null}],
                 "members":{"get":{"kind":"function","name":"get","decorators":[],
                 "parameters":[{"name":"self","kind":"positional or keyword","default":null,"annotation":null}],
                 "returns":{"cls":"ExprName","name":"U"}}}}}}}"#;
    let s = adapt(json).unwrap();
    let ident = get(&s, "pkg.ident").signature.as_ref().unwrap();
    let x = ident.params[0].ty.as_ref().unwrap();
    assert_eq!((x.origin, x.target.as_deref()), (Origin::TypeParam, None));
    let ret = ident.returns.as_ref().unwrap();
    assert_eq!(ret.args[0].text, "T");
    assert_eq!(
        (ret.args[0].origin, ret.args[0].target.clone()),
        (Origin::TypeParam, None)
    );
    assert_eq!(ret.origin, Origin::Builtin);
    assert_eq!(get(&s, "pkg.Box").type_params[0].name, "U");
    let get_ret = get(&s, "pkg.Box.get")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .as_ref()
        .unwrap();
    assert_eq!(
        (get_ret.origin, get_ret.target.as_deref()),
        (Origin::TypeParam, None)
    );
}
