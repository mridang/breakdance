//! Unit tests for `decl`, kept beside the code they check.

use super::*;

/// A split keeps the commas inside brackets.
#[test]
fn a_split_keeps_bracketed_commas() {
    let parts = Text("a: (u8, u8), b: Vec<(K, V)>").split(',');
    assert_eq!(parts, ["a: (u8, u8)", "b: Vec<(K, V)>"]);
}

/// The colon is the first single colon, and a `::` path has none.
#[test]
fn the_colon_is_the_first_single_colon() {
    assert_eq!(
        Text("x: std::fmt::Debug").colon(),
        Some(("x", "std::fmt::Debug"))
    );
    assert_eq!(Text("std::fmt").colon(), None);
}

/// An identifier stops at the first character that cannot be in one.
#[test]
fn an_identifier_stops_at_a_non_identifier() {
    assert_eq!(Text("run<T>(x)").ident(false), "run");
    assert_eq!(Text("a::b::C<T>").ident(true), "a::b::C");
}

/// The `>` of an arrow closes no bracket.
#[test]
fn matching_skips_the_arrow() {
    assert_eq!(Text("<F: Fn() -> u8>").matching(0), Some(14));
}

/// Type arguments leave out lifetimes, and an array has its element type.
#[test]
fn type_arguments_leave_out_lifetimes() {
    assert_eq!(Text("&'a mut Cow<'a, str>").args(), ["str"]);
    assert_eq!(Text("[u8; 4]").args(), ["u8"]);
    assert_eq!(Text("(A, B)").args(), ["A", "B"]);
}

/// Each receiver spelling names its kind, and a plain parameter is none.
#[test]
fn a_receiver_names_its_kind() {
    assert_eq!(Text("self").receiver(), Some("value"));
    assert_eq!(Text("&self").receiver(), Some("ref"));
    assert_eq!(Text("&'a mut self").receiver(), Some("ref_mut"));
    assert_eq!(Text("self: Box<Self>").receiver(), Some("typed"));
    assert_eq!(Text("x: u8").receiver(), None);
}

/// A generic parameter keeps its bounds and default, and a const one its type.
#[test]
fn generic_parameters_keep_bounds_and_defaults() {
    let list = Generic::list("'a: 'b, T: Clone + Send = u8, const N: usize");
    assert_eq!(list[0].name, "'a");
    assert_eq!(list[1].bounds, ["Clone", "Send"]);
    assert_eq!(list[1].default.as_deref(), Some("u8"));
    assert_eq!(list[2].konst.as_deref(), Some("usize"));
}

/// A where-clause reads as each predicate's left side and bounds.
#[test]
fn a_where_clause_reads_as_predicates() {
    let predicates = Text("where T: Clone + Send, U: Into<T>").predicates();
    assert_eq!(
        predicates[0],
        ("T".to_string(), vec!["Clone".into(), "Send".into()])
    );
    assert_eq!(predicates[1].0, "U");
}

/// A function heading reads as its modifiers, name, parameters and return type.
#[test]
fn a_function_heading_reads_as_its_parts() {
    let f = Callable::parse("pub unsafe extern fn run<T>(a: T, b: u8) -> bool").unwrap();
    assert_eq!(f.modifiers, ["unsafe", "extern \"C\""]);
    assert_eq!((f.name, f.generics.len(), f.ret), ("run", 1, Some("bool")));
    assert_eq!(f.params, ["a: T", "b: u8"]);
    assert!(Callable::parse("pub struct S").is_none());
}

/// A re-export exports its alias or last segment, and a glob nothing.
#[test]
fn a_reexport_exports_its_alias_or_last_segment() {
    assert_eq!(Text("pub use a::b::C;").export(), Some("C"));
    assert_eq!(Text("pub use a::C as D;").export(), Some("D"));
    assert_eq!(Text("pub use a::*;").export(), None);
}

/// A deprecation badge gives its version and message.
#[test]
fn a_deprecation_badge_gives_version_and_message() {
    let d = Text("Deprecated since 1.2.0: use x").deprecation();
    assert_eq!(
        (d.since.as_deref(), d.message.as_deref()),
        (Some("1.2.0"), Some("use x"))
    );
    assert_eq!(Text("Deprecated").deprecation().message, None);
}

/// A constant's text gives its type and value.
#[test]
fn a_constant_gives_type_and_value() {
    assert_eq!(Text(": u8 = 3;").typed(), ("u8", Some("3")));
    assert_eq!(Text(": u8;").typed(), ("u8", None));
}

/// A const parameter keeps its default after the type, so a caller may leave it out.
#[test]
fn a_const_parameter_keeps_its_default() {
    let generics = Generic::list("const N: usize = 4");
    assert_eq!(generics[0].name, "N");
    assert_eq!(generics[0].konst.as_deref(), Some("usize"));
    assert_eq!(generics[0].default.as_deref(), Some("4"));
}

/// A const parameter with no default has none.
#[test]
fn a_const_parameter_without_a_default_has_none() {
    let generics = Generic::list("const N: usize");
    assert_eq!(generics[0].konst.as_deref(), Some("usize"));
    assert!(generics[0].default.is_none());
}

/// A glob re-export is told from a named one.
#[test]
fn a_glob_reexport_is_a_glob() {
    assert!(Text("pub use self::gl::*;").is_glob());
    assert!(!Text("pub use self::gl::G1;").is_glob());
    assert!(!Text("pub use self::gl as other;").is_glob());
}
