//! Unit tests for `decl`, kept beside the private code they check.

use super::*;
use crate::model::Origin;

/// The declaration of a symbol of `kind` from `(class, spelling)` pairs.
fn decl<'a>(kind: &'static str, tokens: &[(&'a str, &'a str)]) -> Decl<'a> {
    let tokens = tokens
        .iter()
        .map(|&(kind, spelling)| Token { kind, spelling });
    Decl::new(kind, tokens.collect())
}

#[test]
/// A method's parameters keep their labels, defaults and kinds, and its tail is read.
fn a_method_reads_its_parameters_and_tail() {
    let d = decl(
        "swift.method",
        &[
            ("keyword", "func"),
            ("text", " "),
            ("identifier", "f"),
            (
                "text",
                "(_ a: Int, b c: inout T, d: Int... = 1) async rethrows -> T",
            ),
        ],
    );
    let c = d.callable(&Types::new(&["T"])).expect("a callable");
    let kinds: Vec<ParamKind> = c.params.iter().map(|p| p.kind).collect();
    assert_eq!(
        kinds,
        [
            ParamKind::PositionalOnly,
            ParamKind::ByRef,
            ParamKind::Variadic
        ]
    );
    assert_eq!(c.labels, ["_", "b", "d"]);
    assert_eq!(c.params[1].name, "c");
    assert_eq!(c.params[2].default.as_deref(), Some("1"));
    assert_eq!(c.modifiers(), ["async", "rethrows"]);
    assert_eq!(c.returns.map(|r| r.origin), Some(Origin::TypeParam));
    assert!(c.throws.is_empty() || c.throws[0].text == "any Error");
}

#[test]
/// A plain `throws` throws `any Error`, and a typed one its written type.
fn thrown_types_are_read() {
    let types = Types::new(&[]);
    assert_eq!(Callable::tail("throws", &types).throws[0].text, "any Error");
    assert_eq!(
        Callable::tail("throws(E) -> Int", &types).throws[0].text,
        "E"
    );
}

#[test]
/// The thrown type is read for `throws`, and a `rethrows` callable has none of its own.
fn the_thrown_type_is_none_for_rethrows() {
    let types = Types::new(&[]);
    assert_eq!(
        Callable::tail("throws", &types).thrown_type(),
        Some("any Error")
    );
    assert_eq!(Callable::tail("throws(E)", &types).thrown_type(), Some("E"));
    assert_eq!(
        Callable::tail("async throws -> Int", &types).thrown_type(),
        Some("any Error")
    );
    assert_eq!(Callable::tail("rethrows", &types).thrown_type(), None);
    assert_eq!(Callable::tail("async", &types).thrown_type(), None);
}

#[test]
/// An escaping function type is a block parameter, and an unnamed parameter takes its position.
fn closures_are_blocks_and_unnamed_parameters_take_a_position() {
    let types = Types::new(&[]);
    let (block, label) = Callable::param("cb: @escaping (Int) -> Void", 0, &types);
    assert_eq!((block.kind, label.as_str()), (ParamKind::Block, "cb"));
    let (unnamed, label) = Callable::param("Int", 2, &types);
    assert_eq!((unnamed.name.as_str(), label.as_str()), ("_2", "_"));
}

#[test]
/// An operator's name is not taken for the bracket that opens its parameters.
fn an_operator_name_is_not_a_bracket() {
    let d = decl(
        "swift.func.op",
        &[
            ("keyword", "func"),
            ("text", " "),
            ("identifier", "<"),
            ("text", "(_ a: V) -> Bool"),
        ],
    );
    let c = d.callable(&Types::new(&[])).expect("a callable");
    assert_eq!(c.labels, ["_"]);
}

#[test]
/// Unclosed parameters give no callable, and no parameter list gives an empty one.
fn unclosed_parameters_give_no_callable() {
    let open = decl(
        "swift.method",
        &[("keyword", "func"), ("text", " f(x: (Int")],
    );
    assert!(open.callable(&Types::new(&[])).is_none());
    let bare = decl("swift.enum.case", &[("keyword", "case"), ("text", " a")]);
    let c = bare.callable(&Types::new(&[])).expect("a callable");
    assert!(c.params.is_empty() && c.returns.is_none());
}

#[test]
/// The generic names are kept once, the `where` clause gives bounds and other constraints.
fn generics_and_constraints_are_read() {
    let d = decl(
        "swift.struct",
        &[
            ("keyword", "struct"),
            ("text", " B<"),
            ("genericParameter", "T"),
            ("text", "> where "),
            ("genericParameter", "T"),
            ("text", " : Hashable, E : P, T == U"),
        ],
    );
    assert_eq!(d.generic_names(), ["T"]);
    let params = d.type_params(&Types::new(&["T"]));
    assert_eq!(params[0].bounds[0].text, "Hashable");
    assert_eq!(
        d.other_constraints(),
        [
            json!({"kind": "conformance", "lhs": "E", "rhs": "P"}),
            json!({"kind": "sameType", "lhs": "T", "rhs": "U"}),
        ]
    );
    assert_eq!(
        d.where_clause().as_deref(),
        Some("T : Hashable, E : P, T == U")
    );
}

#[test]
/// Keywords before the introducer are modifiers, and a type member implies `static`.
fn modifiers_come_before_the_introducer() {
    let d = decl(
        "swift.type.property",
        &[
            ("keyword", "nonisolated"),
            ("text", " "),
            ("keyword", "var"),
            ("text", " x: Int { get } = 1"),
        ],
    );
    assert_eq!(d.modifiers(), ["nonisolated", "static"]);
    assert_eq!(d.property_type().as_deref(), Some("Int"));
}

#[test]
/// A case's raw value and an initializer's failable mark follow the introducer.
fn raw_values_and_failable_marks_follow_the_introducer() {
    let case = decl(
        "swift.enum.case",
        &[("keyword", "case"), ("text", " a = 1")],
    );
    assert_eq!(case.raw_value().as_deref(), Some("1"));
    let init = decl("swift.init", &[("keyword", "init"), ("text", "?(x: Int)")]);
    assert_eq!(init.failable(), Some('?'));
}

#[test]
/// A property is get-only when its accessor block has a getter and no setter.
fn a_get_only_property_writes_a_getter_and_no_setter() {
    let property = |tail: &[(&'static str, &'static str)]| {
        let head = [
            ("keyword", "var"),
            ("text", " "),
            ("identifier", "n"),
            ("text", ": Int"),
        ];
        decl("swift.property", &[&head[..], tail].concat())
    };
    assert!(property(&[("text", " { get }")]).is_get_only());
    assert!(property(&[("text", " { get async throws }")]).is_get_only());
    assert!(!property(&[("text", " { get set }")]).is_get_only());
    assert!(!property(&[("text", " { get nonmutating set }")]).is_get_only());
    assert!(!property(&[]).is_get_only());
}

#[test]
/// The attributes before the introducer that a caller sees are kept; compiler hints, underscored
/// attributes and the attributes of a parameter are not.
fn leading_attributes_leave_out_compiler_hints() {
    let d = decl(
        "swift.method",
        &[
            ("attribute", "@MainActor"),
            ("text", "\n"),
            ("attribute", "@available"),
            ("text", "(iOS 15, *)\n"),
            ("attribute", "@_spi"),
            ("text", "(X)\n"),
            ("attribute", "@MainActor"),
            ("keyword", "func"),
            ("text", " "),
            ("identifier", "f"),
            ("text", "(_ g: "),
            ("attribute", "@escaping "),
            ("text", "() -> Void)"),
        ],
    );
    assert_eq!(d.leading_attributes(), ["@MainActor"]);
}

#[test]
/// An associated type's bounds are the comma-separated list after its `:`, and a default is not one.
fn an_associated_type_reads_its_bounds_and_default() {
    let item = |tail: &[(&'static str, &'static str)]| {
        let head = [
            ("keyword", "associatedtype"),
            ("text", " "),
            ("identifier", "Item"),
        ];
        decl("swift.associatedtype", &[&head[..], tail].concat())
    };
    assert!(item(&[]).associated_bounds().is_empty());
    assert_eq!(
        item(&[("text", " : Hashable")]).associated_bounds(),
        ["Hashable"]
    );
    assert_eq!(
        item(&[("text", " : Hashable, Codable = Int where Self : P")]).associated_bounds(),
        ["Hashable", "Codable"]
    );
    assert!(!item(&[("text", " : Hashable")]).has_associated_default());
    assert!(item(&[("text", " = Int")]).has_associated_default());
}

#[test]
/// An attribute DocC writes as an `@` token and a name token is one attribute, `@escaping` stays
/// one, and the attributes that only guide the compiler are left out of the ones a caller sees.
fn attributes_written_in_two_tokens_are_read_whole() {
    let d = decl(
        "swift.func",
        &[
            ("attribute", "@"),
            ("attribute", "MainActor"),
            ("text", " "),
            ("attribute", "@"),
            ("attribute", "available"),
            ("text", "(macOS 14, *) "),
            ("attribute", "@discardableResult"),
            ("text", " "),
            ("keyword", "func"),
            ("text", " "),
            ("identifier", "f"),
            ("text", "()"),
        ],
    );
    assert_eq!(
        d.annotations(),
        ["@MainActor", "@available", "@discardableResult"]
    );
    assert_eq!(d.leading_attributes(), ["@MainActor"]);
}

#[test]
/// A protocol is class-bound when `AnyObject` or `class` is among its parents, and no other
/// declaration is.
fn a_protocol_lists_its_class_constraint() {
    let header = |parents: &'static str| {
        let tokens = [
            ("keyword", "protocol"),
            ("text", " "),
            ("identifier", "P"),
            ("text", parents),
        ];
        decl("swift.protocol", &tokens).is_class_bound()
    };
    assert!(header(" : AnyObject"));
    assert!(header(" : Sendable, AnyObject"));
    assert!(header(" : class"));
    assert!(!header(""));
    assert!(!header(" : Sendable"));
    assert!(!header(" : AnyObjectLike"));
    let structure = decl(
        "swift.struct",
        &[
            ("keyword", "struct"),
            ("text", " "),
            ("identifier", "S"),
            ("text", " : AnyObject"),
        ],
    );
    assert!(!structure.is_class_bound());
}
