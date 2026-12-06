//! Unit tests for `decl`, kept beside the code they check.

use super::*;

/// The names and types of a list, as pairs.
fn pairs(list: &[Named]) -> Vec<(&str, &str)> {
    list.iter()
        .map(|n| (n.name.as_str(), n.ty.as_str()))
        .collect()
}

/// A bracket closes only on its own kind, so a stray `(` does not hide the closing `}`.
#[test]
fn a_bracket_closes_on_its_own_kind() {
    assert_eq!(Code("{ Bad( }").close(0), Some(7));
    assert_eq!(Code("[a(]").close(0), Some(3));
    assert_eq!(Code("x").close(0), None);
}

/// Names without a type share the type of the next entry that has one.
#[test]
fn grouped_names_share_the_next_type() {
    let list = Code("a, b int, c ...string").params();
    assert_eq!(
        pairs(&list),
        [("a", "int"), ("b", "int"), ("c", "...string")]
    );
}

/// A list that names no entry gives each piece as a type.
#[test]
fn an_unnamed_list_gives_types() {
    let list = Code("int, func(int) bool, error").params();
    assert_eq!(
        pairs(&list),
        [("", "int"), ("", "func(int) bool"), ("", "error")]
    );
}

/// A method declaration reads its receiver, type parameters, parameters and results.
#[test]
fn a_method_reads_every_part() {
    let f = Func::parse("func (b *Box[K, V]) Get[T any](k K, rest ...T) (V, bool)").unwrap();
    assert_eq!(f.name, "Get");
    assert_eq!(f.receiver.as_deref(), Some("*Box[K, V]"));
    assert_eq!(pairs(&f.tparams), [("T", "any")]);
    assert_eq!(pairs(&f.results), [("", "V"), ("", "bool")]);
    assert!(f.variadic());
    assert_eq!(f.scope(), ["T", "K", "V"]);
}

/// A declaration that is not a function, or never closes, does not parse.
#[test]
fn a_broken_function_does_not_parse() {
    assert!(Func::parse("func Broken(a int").is_none());
    assert!(Func::parse("var X = 1").is_none());
}

/// A struct reads named, grouped and embedded fields with their tags.
#[test]
fn a_struct_reads_its_fields() {
    let text = "type Box[K any] struct {\n\tKey K `json:\"k\"`\n\tA, B int // c\n\t*q.Base\n}";
    let t = TypeDecl::parse(text).unwrap();
    let all = t.fields();
    let fields: Vec<(&str, &str, &str, bool)> = all
        .iter()
        .map(|f| (f.name.as_str(), f.ty.as_str(), f.tag.as_str(), f.embedded))
        .collect();
    assert_eq!(
        fields,
        [
            ("Key", "K", "`json:\"k\"`", false),
            ("A", "int", "", false),
            ("B", "int", "", false),
            ("Base", "*q.Base", "", true),
        ]
    );
    assert_eq!(t.scope(), ["K"]);
    assert_eq!(t.embeds(), ["*q.Base"]);
}

/// An interface reads its methods and embeds, and leaves out unions and `~` terms.
#[test]
fn an_interface_reads_methods_and_embeds() {
    let text = "type I interface {\n\t~int | ~string\n\tfmt.Stringer\n\tName() string\n}";
    let t = TypeDecl::parse(text).unwrap();
    let names: Vec<String> = t.methods().into_iter().map(|m| m.name).collect();
    assert_eq!(names, ["Name"]);
    assert_eq!(t.embeds(), ["fmt.Stringer"]);
}

/// A line that opens a block runs on until the block closes.
#[test]
fn a_multi_line_member_stays_whole() {
    let t = TypeDecl::parse("type S struct {\n\tIn struct {\n\t\tX int\n\t}\n}").unwrap();
    assert!(matches!(&t.shape, Shape::Struct(lines) if lines == &["In struct { X int }"]));
}

/// Aliases, defined types and arrays are told apart.
#[test]
fn aliases_and_defined_types_are_told_apart() {
    let alias = TypeDecl::parse("type A = http.Client").unwrap();
    assert!(matches!(alias.shape, Shape::Alias(ref t) if t == "http.Client"));
    let array = TypeDecl::parse("type Arr [4]byte").unwrap();
    assert!(array.tparams.is_empty());
    assert!(matches!(array.shape, Shape::Defined(ref t) if t == "[4]byte"));
    assert!(TypeDecl::parse("var X int").is_none());
}

/// A value group gives one value per name, with each value's untyped kind.
#[test]
fn a_value_group_gives_each_name() {
    let values = ValueDecl::parse("const (\n\tA Mode = iota\n\tC, D = 1, 2\n\tE = 'x' // c\n)");
    let read: Vec<(&str, &str, &str)> = values
        .iter()
        .map(|v| (v.name.as_str(), v.ty.as_str(), v.value.as_str()))
        .collect();
    assert_eq!(
        read,
        [
            ("A", "Mode", "iota"),
            ("C", "", "1, 2"),
            ("D", "", "1, 2"),
            ("E", "", "'x'")
        ]
    );
    assert_eq!(values[3].untyped(), "untyped rune");
    assert!(ValueDecl::parse("type X int").is_empty());
}

/// The untyped kind follows the literal, sign included.
#[test]
fn the_untyped_kind_follows_the_literal() {
    let kind = |value: &str| {
        let v = ValueDecl::parse(&format!("const X = {value}"));
        v[0].untyped()
    };
    assert_eq!(kind("\"s\""), "untyped string");
    assert_eq!(kind("-1"), "untyped int");
    assert_eq!(kind("+2.5"), "untyped float");
    assert_eq!(kind("true"), "untyped bool");
    assert_eq!(kind("f()"), "");
}

/// An interface whose page notes that it has unexported methods is sealed, and one without the
/// note is not.
#[test]
fn an_interface_with_unexported_methods_is_sealed() {
    let sealed = TypeDecl::parse(
        "type I interface {\n\tM1()\n\t// contains filtered or unexported methods\n}",
    )
    .unwrap();
    assert!(sealed.sealed);
    let open = TypeDecl::parse("type I interface {\n\tM1()\n}").unwrap();
    assert!(!open.sealed);
}
