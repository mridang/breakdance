//! Unit tests for `convert`, kept beside the code they check.

use super::*;
use crate::languages::go::parsers::pkgsite::page::read;

/// The page of package `path` with the given body.
fn page(path: &str, body: &str) -> Package {
    let head = format!("<html><head><title>x package - {path} - Go Packages</title></head>");
    read(&format!("{head}<body>{body}</body></html>")).unwrap()
}

/// The module is the common path, cut to the root after a domain, with its major version.
#[test]
fn the_module_is_the_shared_root() {
    let module = |paths: &[&str]| {
        let pages: Vec<Package> = paths.iter().map(|p| page(p, "")).collect();
        Conversion::module(&pages)
    };
    assert_eq!(
        module(&["github.com/o/r/v3/a", "github.com/o/r/v3/b"]),
        "github.com/o/r/v3"
    );
    assert_eq!(
        module(&["github.com/o/r/a/b", "github.com/o/r/a/c"]),
        "github.com/o/r"
    );
    assert_eq!(module(&["ex.com/m/p"]), "ex.com/m/p");
}

/// A method goes under its receiver type, or is noted when the type is not on the page.
#[test]
fn methods_go_under_their_receiver() {
    let pages = [page(
        "ex.com/m",
        "<h3 id=\"T\" data-kind=\"type\">t</h3><pre>type T struct{}</pre>\
         <h4 id=\"T.M\" data-kind=\"method\">m</h4><pre>func (t *T) M(xs ...int) (int, error)</pre>\
         <h4 id=\"G.X\" data-kind=\"method\">x</h4><pre>func (G) X()</pre>",
    )];
    let snapshot = Conversion::new(&pages).snapshot();
    let m = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "ex.com/m.T.M")
        .unwrap();
    assert_eq!(m.modifiers, ["pointer-receiver"]);
    assert_eq!(m.ext["variadicParamType"], "[]int");
    let sig = m.signature.as_ref().unwrap();
    assert_eq!(sig.params[0].kind, ParamKind::Variadic);
    assert_eq!(sig.returns.as_ref().unwrap().text, "(int, error)");
    let reasons: Vec<&str> = snapshot
        .unresolved
        .iter()
        .map(|u| u.reason.as_str())
        .collect();
    assert!(reasons.contains(&"method X: receiver type G not on page"));
}

/// A `Deprecated:` paragraph deprecates the symbol, and the package is internal by its path.
#[test]
fn docs_deprecate_and_paths_hide() {
    let pages = [page(
        "ex.com/m/internal/p",
        "<h3 id=\"F\" data-kind=\"function\">f</h3><pre>func F()</pre>\
         <p>F does.</p><p>Deprecated: use G.</p>",
    )];
    let snapshot = Conversion::new(&pages).snapshot();
    let f = snapshot
        .symbols
        .iter()
        .find(|s| s.id.ends_with(".F"))
        .unwrap();
    let message = f.deprecated.as_ref().and_then(|d| d.message.as_deref());
    assert_eq!(message, Some("use G."));
    assert_eq!(f.visibility, Visibility::Internal);
    assert_eq!(f.ext["visibility"], "internal");
}

/// A type is located by its source link, and its fields inherit its file as derived.
#[test]
fn fields_inherit_the_file_of_their_type() {
    let pages = [page(
        "ex.com/m",
        "<h3 id=\"T\" data-kind=\"type\">type <a class=\"Documentation-source\" \
         href=\"/files/m/ex.com/m/t.go#L5\">T</a></h3><pre>type T struct {\n\tX int\n}</pre>",
    )];
    let snapshot = Conversion::new(&pages).snapshot();
    let find = |id: &str| snapshot.symbols.iter().find(|s| s.id == id).unwrap();
    let t = find("ex.com/m.T");
    let at = t.location.clone().unwrap();
    assert_eq!((at.file.as_str(), at.line), ("t.go", Some(5)));
    assert!(!t.ext.contains_key("location.derived"));
    let x = find("ex.com/m.T.X");
    let at = x.location.clone().unwrap();
    assert_eq!((at.file.as_str(), at.line), ("t.go", None));
    assert_eq!(x.ext["location.derived"], true);
    assert!(find("ex.com/m").location.is_none());
}

/// A field takes its type's file together with whether a source link named it.
#[test]
fn fields_of_a_linked_type_are_linked_too() {
    let pages = [page(
        "ex.com/m",
        "<h3 id=\"T\" data-kind=\"type\">type <a class=\"Documentation-source\" \
         href=\"https://github.com/o/r/blob/v1/m/t.go#L5\">T</a></h3><pre>type T struct {\n\tX int\n}</pre>",
    )];
    let snapshot = Conversion::new(&pages).snapshot();
    let x = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "ex.com/m.T.X")
        .unwrap();
    let at = x.location.clone().unwrap();
    assert_eq!(
        (at.file.as_str(), at.line, at.linked),
        ("m/t.go", None, true)
    );
}

/// A sealed interface carries the `sealed` modifier, so a change that seals it is visible.
#[test]
fn a_sealed_interface_is_marked_sealed() {
    let pages = [page(
        "ex.com/m",
        "<h3 id=\"I\" data-kind=\"type\">type I</h3><pre>type I interface {\n\tM1()\n\t// contains \
         filtered or unexported methods\n}</pre>",
    )];
    let snapshot = Conversion::new(&pages).snapshot();
    let i = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "ex.com/m.I")
        .unwrap();
    assert_eq!(i.modifiers, ["sealed"]);
}

/// A variable whose value is a function literal has the signature of that function, and its body
/// is not kept as a value, so an edited body is not an API change.
#[test]
fn a_function_variable_has_the_signature_of_its_literal() {
    let pages = [page(
        "ex.com/m",
        "<section class=\"Documentation-variables\"><pre><span id=\"Hello\" data-kind=\"variable\">\
         var Hello = func(who []string) string {\n\treturn &#34;hi&#34;\n}</span></pre></section>",
    )];
    let snapshot = Conversion::new(&pages).snapshot();
    let hello = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "ex.com/m.Hello")
        .unwrap();
    assert_eq!(hello.kind, Kind::Variable);
    assert!(hello.value.is_none() && hello.ty.is_none());
    let sig = hello.signature.as_ref().unwrap();
    assert_eq!(sig.params[0].name, "who");
    assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "[]string");
    assert_eq!(sig.returns.as_ref().unwrap().text, "string");
}
