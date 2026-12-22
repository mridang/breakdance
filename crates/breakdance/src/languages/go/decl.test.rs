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

/// A single type term is a type set, so it is not an embedded interface, while a name is.
#[test]
fn an_interface_with_one_type_term_has_a_type_set() {
    let set = |line: &str| TypeDecl::parse(&format!("type I interface {{\n\t{line}\n}}")).unwrap();
    for term in ["int", "float64", "[]byte", "map[string]int", "*int"] {
        assert_eq!(set(term).type_set(), [term], "{term}");
        assert!(set(term).embeds().is_empty(), "{term}");
    }
    for name in ["fmt.Stringer", "Reader", "comparable", "error"] {
        assert!(set(name).type_set().is_empty(), "{name}");
        assert_eq!(set(name).embeds(), [name], "{name}");
    }
}

/// A defined type, a struct and an interface give the type they are written over, and an alias
/// gives none.
#[test]
fn a_declaration_gives_the_type_it_is_written_over() {
    let under = |text: &str| TypeDecl::parse(text).unwrap().underlying();
    assert_eq!(under("type Ints []int").as_deref(), Some("[]int"));
    assert_eq!(under("type Cb func(int)").as_deref(), Some("func(int)"));
    assert_eq!(
        under("type N interface {\n\tM()\n\tK()\n}").as_deref(),
        Some("interface{M(); K()}")
    );
    assert_eq!(
        under("type S struct {\n\tA int\n}").as_deref(),
        Some("struct{A int}")
    );
    assert_eq!(under("type A = int"), None);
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
            ("A", "Mode", "0"),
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

/// A function literal reads as the function type it declares, without its body.
#[test]
fn a_function_literal_reads_as_its_signature() {
    let f = Func::literal("func(who []string) string { return \"hi\" }").unwrap();
    assert_eq!(f.name, "");
    assert_eq!(pairs(&f.params), [("who", "[]string")]);
    assert_eq!(pairs(&f.results), [("", "string")]);
    let bare = Func::literal("func() {\n}").unwrap();
    assert!(bare.params.is_empty() && bare.results.is_empty());
    assert!(Func::literal("struct{}{}").is_none());
    assert!(Func::literal("func() interface{} { return nil }").is_none());
}

/// A function variable keeps its literal, so its value reads as a function.
#[test]
fn a_function_variable_is_read_from_its_literal() {
    let decls = ValueDecl::parse("var Hello = func(who []string) string {\n\treturn \"hi\"\n}");
    assert_eq!(decls[0].name, "Hello");
    assert!(Func::literal(&decls[0].value).is_some());
}

/// A constant spec without an expression repeats the one before it, with `iota` set to its own
/// index in the group, so a moved `iota` moves the values.
#[test]
fn a_repeated_constant_counts_iota_from_its_own_index() {
    let values = |text: &str| -> Vec<(String, String, String)> {
        ValueDecl::parse(text)
            .into_iter()
            .map(|v| (v.name, v.ty, v.value))
            .collect()
    };
    let before = values("const (\n\tTierA Tier = iota\n\tTierB\n\tTierC\n)");
    let after = values("const (\n\tTierB Tier = iota\n\tTierA\n\tTierC\n)");
    let pick = |all: &[(String, String, String)], name: &str| {
        all.iter().find(|(n, _, _)| n == name).unwrap().2.clone()
    };
    assert_eq!(pick(&before, "TierA"), "0");
    assert_eq!(pick(&before, "TierB"), "1");
    assert_eq!(pick(&after, "TierA"), "1");
    assert_eq!(pick(&after, "TierB"), "0");
    assert_eq!(pick(&after, "TierC"), "2");
    assert_eq!(before[1].1, "Tier");
}

/// A repeated expression has `iota` replaced by the index, and its integer value is the value.
#[test]
fn iota_inside_an_expression_is_replaced_by_the_index() {
    let values = ValueDecl::parse("const (\n\tA = 1 << iota\n\tB\n)");
    assert_eq!(values[0].value, "1");
    assert_eq!(values[1].value, "2");
    let named = ValueDecl::parse("const X = iotas + iota");
    assert_eq!(named[0].value, "iotas + 0");
}

#[test]
fn a_constraint_interface_reads_its_type_set_lines() {
    let decl =
        TypeDecl::parse("type Number interface {\n\t~int | ~string\n\tString() string\n}").unwrap();
    assert_eq!(decl.type_set(), ["~int | ~string"]);
    assert!(decl.embeds().is_empty());
}

/// A variable that names no type has the default type of its literal or the type its composite
/// literal names.
#[test]
fn a_variable_without_a_type_gets_the_type_of_its_value() {
    let inferred = |value: &str| ValueDecl::parse(&format!("var X = {value}"))[0].inferred();
    assert_eq!(inferred("1"), "int");
    assert_eq!(inferred("-2.5"), "float64");
    assert_eq!(inferred("'x'"), "rune");
    assert_eq!(inferred("\"s\""), "string");
    assert_eq!(inferred("true"), "bool");
    assert_eq!(inferred("1e3"), "float64");
    assert_eq!(inferred("0x1F"), "int");
    assert_eq!(inferred("5 * time.Second"), "");
    assert_eq!(inferred("1 + 2"), "");
    assert_eq!(inferred("\"a\" + \"b\""), "");
    assert_eq!(inferred("1, \"s\""), "");
    assert_eq!(inferred("[2]int{}"), "[2]int");
    assert_eq!(inferred("[]string{\"a\", \"b\"}"), "[]string");
    assert_eq!(inferred("map[string]int{\"a\": 1}"), "map[string]int");
    assert_eq!(inferred("&Box{A: 1}"), "*Box");
    assert_eq!(inferred("pkg.Box[int]{}"), "pkg.Box[int]");
    assert_eq!(inferred("[...]int{1, 2}"), "");
    assert_eq!(inferred("struct{}{}"), "");
    assert_eq!(inferred("New()"), "");
    assert_eq!(inferred("Box{}.Field"), "");
}

/// The names of a func type's parameters and results are dropped, grouped names included.
#[test]
fn a_func_type_loses_its_parameter_and_result_names() {
    let bare = |text: &str| Code(text).without_func_names();
    assert_eq!(bare("func(a int)"), "func(int)");
    assert_eq!(
        bare("func(a, b int, c ...string) (n int, err error)"),
        "func(int, int, ...string) (int, error)"
    );
    assert_eq!(bare("func(int, string) error"), "func(int, string) error");
    assert_eq!(
        bare("func(cb func(x int) (y int)) map[string]func(z int)"),
        "func(func(int) int) map[string]func(int)"
    );
    assert_eq!(
        bare("func(ch chan int, m map[string]int)"),
        "func(chan int, map[string]int)"
    );
    assert_eq!(bare("[]func(a int)"), "[]func(int)");
    assert_eq!(bare("myfunc(a int)"), "myfunc(a int)");
    assert_eq!(bare("int"), "int");
}

/// A constant that is an integer expression has the value the compiler computes, so writing
/// `2 * 3` as `6` is the same constant, and a different value is still a different one.
#[test]
fn an_integer_expression_is_read_as_its_value() {
    let value = |text: &str| ValueDecl::parse(text).remove(0).value;
    assert_eq!(value("const Six = 2 * 3"), "6");
    assert_eq!(value("const Six = 6"), "6");
    assert_eq!(value("const Mask int = 0xff &^ 0xf"), "240");
    assert_eq!(value("const Seven = 2*3 + 1"), "7");
    assert_eq!(value("const S = \"a\" + \"b\""), "\"ab\"");
    assert_eq!(value("const S = \"ab\""), "\"ab\"");
    assert_eq!(value("const S = `a` + `b`"), "\"ab\"");
    assert_eq!(value("const S = `ab`"), "\"ab\"");
    assert_eq!(value("const H = 1.0 / 2"), "0.5");
    assert_eq!(value("const H = 0.5"), "0.5");
    assert_eq!(value("const D = time.Second * 2"), "time.Second * 2");
    assert_eq!(value("var V = 2 * 3"), "2 * 3");
}

/// A constraint spread over several lines reads as one line, with its members joined by `; `.
#[test]
fn a_constraint_over_several_lines_reads_on_one_line() {
    let text = "interface {\n\tfmt.Stringer\n\tLen() int // the size\n}";
    assert_eq!(
        Code(text).one_line(),
        "interface { fmt.Stringer; Len() int }"
    );
    assert_eq!(Code("~int | ~string").one_line(), "~int | ~string");
}
