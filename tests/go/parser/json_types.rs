//! Checks generics, embedded types, predeclared names and external origins read from JSON.

use crate::common::*;
use super_ast::model::*;

#[test]
fn generics_and_multiple_results() {
    let s = snap();
    let c = find(&s, &format!("{M}/pkg/authentication.Context"));
    assert_eq!(c.type_params.len(), 1);
    assert_eq!(c.type_params[0].name, "T");
    let b = &c.type_params[0].bounds[0];
    assert_eq!(b.text, format!("{M}/pkg/authentication.Ctx"));
    assert_eq!(b.origin, Origin::Internal);
    assert_eq!(
        b.target.as_deref(),
        Some(&*format!("{M}/pkg/authentication.Ctx"))
    );
    let m = find(
        &s,
        &format!("{M}/pkg/authentication.AuthenticationChecker.IsAuthenticated"),
    );
    assert_eq!(m.kind, Kind::Method);
    let r = m.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(r.text, "(T, error)");
    assert_eq!(r.args.len(), 2);
    assert_eq!(m.ext["results"].as_array().unwrap().len(), 2);
}

#[test]
fn struct_methods_and_embeds() {
    let s = snap();
    let m = find(
        &s,
        &format!("{M}/pkg/authentication.Authenticator.Authenticate"),
    );
    assert!(m.modifiers.contains(&"pointer-receiver".to_string()));
    assert_eq!(
        m.parent.as_deref(),
        Some(&*format!("{M}/pkg/authentication.Authenticator"))
    );
    let e = find(&s, &format!("{M}/pkg/authentication/oidc.Ctx"));
    assert_eq!(e.supertypes[0].relation, "embeds");
    assert_eq!(e.supertypes[0].ty.origin, Origin::Internal);
    let a = find(&s, &format!("{M}/pkg/authentication/oidc.DefaultContext"));
    assert!(a.modifiers.contains(&"alias".to_string()));
    assert!(a.ty.as_ref().unwrap().args.len() == 2);
    let d = find(&s, &format!("{M}/pkg/authentication.HandlerInitializer"));
    assert!(d.modifiers.contains(&"defined".to_string()));
}

#[test]
fn type_params_predeclared_and_external_origins() {
    let s = snap();
    let c = find(
        &s,
        &format!("{M}/pkg/authentication.AuthenticationChecker.IsAuthenticated"),
    );
    let t = &c.signature.as_ref().unwrap().returns.as_ref().unwrap().args[0];
    assert_eq!(
        (t.text.as_str(), t.origin, t.target.as_deref()),
        ("T", Origin::TypeParam, None)
    );
    let g = find(&s, &format!("{M}/pkg/authentication.InMemorySessions.Get"));
    let t = &g.signature.as_ref().unwrap().returns.as_ref().unwrap().args[0];
    assert_eq!(t.origin, Origin::TypeParam);
    let o = find(&s, &format!("{M}/pkg/authentication/oidc.Ctx"));
    assert_eq!(o.type_params[0].bounds[0].origin, Origin::External);
    let mut refs = Vec::new();
    for sym in &s.symbols {
        let mut stack: Vec<&TypeRef> = sym.ty.iter().collect();
        stack.extend(sym.supertypes.iter().map(|x| &x.ty));
        stack.extend(sym.type_params.iter().flat_map(|p| &p.bounds));
        if let Some(sig) = &sym.signature {
            stack.extend(sig.params.iter().filter_map(|p| p.ty.as_ref()));
            stack.extend(sig.returns.iter());
        }
        while let Some(t) = stack.pop() {
            refs.push(t);
            stack.extend(&t.args);
        }
    }
    let predeclared: Vec<_> = refs
        .iter()
        .filter(|t| t.text == "error" || t.text == "any")
        .collect();
    assert!(!predeclared.is_empty());
    assert!(predeclared.iter().all(|t| t.origin == Origin::Builtin));
    let ext = &o.type_params[0].bounds[0];
    assert_eq!(ext.text, "github.com/zitadel/oidc/v3/pkg/oidc.IDClaims");
    assert_eq!(
        (ext.origin, ext.target.as_deref()),
        (Origin::External, None)
    );
}
