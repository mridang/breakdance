//! Unit tests for `types`, kept beside the code they check.

use super::*;

/// The link texts of a page that names `Box` and `IStore`.
fn links() -> BTreeMap<String, String> {
    [("Box", "Lib.Box`1"), ("IStore", "Lib.IStore`2")]
        .map(|(text, uid)| (text.to_string(), uid.to_string()))
        .into()
}

/// The types of a package `Lib` that declares a class and a struct.
fn types() -> Types {
    let kinds = [("Lib.Box`1", "class"), ("Lib.Point", "struct")];
    Types::new("Lib", kinds.map(|(u, k)| (u.to_string(), k)).into_iter())
}

#[test]
/// Keywords, links, generic arity, tuples and array ranks become a uid.
fn uid_of_shown_text() {
    let scope = Scope::of_names(&["T"]);
    let uid = |text: &str| Types::uid(text, &links(), &scope);
    assert_eq!(uid("int?"), "System.Int32");
    assert_eq!(uid("Box<T>[]"), "Lib.Box`1{T}[]");
    assert_eq!(uid("List<string>"), "List`1{System.String}");
    assert_eq!(
        uid("(int, string)"),
        "System.ValueTuple{System.Int32,System.String}"
    );
    assert_eq!(uid("int[,]"), "System.Int32[,]");
}

#[test]
/// A name in scope is not resolved through the links.
fn uid_keeps_a_scoped_name() {
    let scope = Scope::of_names(&["Box"]);
    assert_eq!(Types::uid("Box", &links(), &scope), "Box");
}

#[test]
/// Braces become angle brackets and positional references take the scope's names.
fn clr_text_of_a_uid() {
    let scope = Scope::default()
        .with_type_params(&["T"])
        .with_method_params(&["U"]);
    assert_eq!(Types::clr("Lib.Box{`0}", &scope), "Lib.Box<T>");
    assert_eq!(
        Types::clr("System.Func{`0,``0}", &scope),
        "System.Func<T,U>"
    );
    assert_eq!(Types::clr("System.Int32@", &scope), "System.Int32");
    assert_eq!(Types::clr("``3", &scope), "``3");
}

#[test]
/// A generic name is looked up with its arity, so it targets the declared generic type.
fn parse_finds_a_generic_type() {
    let t = types().parse("Lib.Box<System.Int32>", &Scope::default());
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target.as_deref(), Some("Lib.Box`1"));
    assert_eq!(t.args[0].origin, Origin::Builtin);
}

#[test]
/// A `?` annotates, nullable context 1 makes a reference type not-annotated, and a value type
/// stays unknown.
fn reference_nullability() {
    let scope = Scope::default();
    let types = types();
    assert_eq!(
        types
            .reference("System.String", "string?", &scope, None)
            .nullable,
        Some(true)
    );
    let plain = types.reference("System.String", "string", &scope, Some(1));
    assert_eq!(plain.nullable, Some(false));
    let value = types.reference("Lib.Point", "Point", &scope, Some(1));
    assert_eq!(value.nullable, None);
    let wrapped = types.reference("System.Nullable{System.Int32}", "int?", &scope, None);
    assert_eq!(wrapped.text, "System.Int32?");
}

#[test]
/// Special constraints are builtin.
fn special_bound_is_builtin() {
    let t = types().bound("new()", &Scope::default());
    assert_eq!(t.origin, Origin::Builtin);
}
