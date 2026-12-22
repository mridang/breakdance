//! Findings read from gopages package pages, for the changes the pages show that leave every caller
//! compiling and for the neighbouring changes that still break them.

use crate::common::html_findings;
use breakdance::ir::rule::{Finding, Severity};

/// The gopages page of the package `ex.com/m/p`, with the file `a.go` and the given body.
pub fn page(body: &str) -> String {
    page_at("ex.com/m/p", body)
}

/// The gopages page of the package at `path`, with the file `a.go` and the given body.
pub fn page_at(path: &str, body: &str) -> String {
    format!(
        "<html><head><title>p - GoPages</title></head><body><h1>Package p</h1>\
         <div id=\"pkg-files\"><a href=\"/src/{path}/a.go.html\">a.go</a></div>{body}</body></html>"
    )
}

/// A function heading with its declaration.
pub fn func(name: &str, decl: &str) -> String {
    format!(
        "<h2 id=\"{name}\">func <a href=\"/src/ex.com/m/p/a.go.html#L3\">{name}</a></h2><pre>{decl}</pre>"
    )
}

/// A type heading with its declaration.
pub fn ty(name: &str, decl: &str) -> String {
    format!(
        "<h2 id=\"{name}\">type <a href=\"/src/ex.com/m/p/a.go.html#L5\">{name}</a></h2><pre>{decl}</pre>"
    )
}

/// A method heading with its declaration.
pub fn method(owner: &str, name: &str, decl: &str) -> String {
    format!(
        "<h3 id=\"{owner}.{name}\">func ({owner}) <a href=\"/src/ex.com/m/p/a.go.html#L9\">{name}</a></h3><pre>{decl}</pre>"
    )
}

/// A constants section with one declaration block.
pub fn consts(decl: &str) -> String {
    format!("<h2 id=\"pkg-constants\">Constants</h2><pre>{decl}</pre>")
}

/// The messages of the findings between the bodies of two versions of the package.
pub fn messages(old: &str, new: &str) -> Vec<String> {
    let found = html_findings(&[&page(old)], &[&page(new)]);
    found.into_iter().map(|f| f.message).collect()
}

/// The findings between the bodies of two versions of the package.
pub fn findings(old: &str, new: &str) -> Vec<Finding> {
    html_findings(&[&page(old)], &[&page(new)])
}

/// Asserts that the change between the two bodies is not reported.
pub fn silent(old: &str, new: &str) {
    let found = messages(old, new);
    assert!(found.is_empty(), "reported {found:?}");
}

/// Asserts that the change between the two bodies is reported, with a message that has `word`.
pub fn reported(old: &str, new: &str, word: &str) {
    let found = messages(old, new);
    assert!(
        found.iter().any(|message| message.contains(word)),
        "{word:?} not in {found:?}"
    );
}

#[test]
fn renaming_the_type_parameters_of_a_function_is_not_reported() {
    silent(
        &func("Map", "func Map[T, U any](v T, f func(T) U) U"),
        &func("Map", "func Map[A, B any](v A, f func(A) B) B"),
    );
}

#[test]
fn changing_a_type_that_uses_a_renamed_type_parameter_is_reported() {
    let old = func("Map", "func Map[T, U any](v T, f func(T) U) U");
    reported(
        &old,
        &func("Map", "func Map[A, B any](v []A, f func(A) B) B"),
        "parameter v",
    );
    reported(
        &old,
        &func("Map", "func Map[A, B any](v A, f func(A) B) string"),
        "now returns string",
    );
    reported(
        &old,
        &func("Map", "func Map[A, B any](v B, f func(A) B) B"),
        "parameter v",
    );
}

#[test]
fn renaming_the_type_parameter_of_a_method_receiver_is_not_reported() {
    silent(
        &(ty("Ring", "type Ring[T any] struct{}")
            + &method("Ring", "Get", "func (r Ring[T]) Get() T")),
        &(ty("Ring", "type Ring[E any] struct{}")
            + &method("Ring", "Get", "func (r Ring[E]) Get() E")),
    );
    silent(
        &(ty("Ring", "type Ring[T any] struct{}")
            + &method("Ring", "Get", "func (r Ring[T]) Get() T")),
        &(ty("Ring", "type Ring[T any] struct{}")
            + &method("Ring", "Get", "func (r Ring[E]) Get() E")),
    );
}

#[test]
fn changing_the_result_of_a_method_on_a_renamed_receiver_is_reported() {
    reported(
        &(ty("Ring", "type Ring[T any] struct{}")
            + &method("Ring", "Get", "func (r Ring[T]) Get() T")),
        &(ty("Ring", "type Ring[E any] struct{}")
            + &method("Ring", "Get", "func (r Ring[E]) Get() int")),
        "now returns int",
    );
}

#[test]
fn renaming_the_type_parameter_of_a_type_is_not_reported_but_changing_its_bound_is() {
    let decl = |name: &str, bound: &str| {
        ty(
            "Box",
            &format!("type Box[{name} {bound}] struct{{ V {name} }}"),
        )
    };
    silent(&decl("T", "any"), &decl("E", "any"));
    reported(&decl("T", "any"), &decl("E", "comparable"), "Box");
}

#[test]
fn a_constant_written_as_its_folded_value_is_not_a_change() {
    silent(&consts("const Six = 2 * 3"), &consts("const Six = 6"));
    silent(&consts("const Six = 6"), &consts("const Six = 2 * 3"));
    silent(&consts("const Mask = 0x10"), &consts("const Mask = 16"));
}

#[test]
fn a_constant_whose_folded_value_differs_is_reported() {
    reported(
        &consts("const Six = 2 * 3"),
        &consts("const Six = 7"),
        "Six changed from 6 to 7",
    );
    reported(
        &consts("const Six = 6"),
        &consts("const Six = 2 * 4"),
        "Six changed from 6 to 8",
    );
}

#[test]
fn an_alias_retargeted_to_another_alias_of_the_same_type_is_not_reported() {
    let aliases = |chain: &str| {
        ty("Base2", "type Base2 = int") + &ty("Chain", &format!("type Chain = {chain}"))
    };
    silent(&aliases("int"), &aliases("Base2"));
    silent(&aliases("Base2"), &aliases("int"));
}

#[test]
fn an_alias_retargeted_to_another_type_is_reported() {
    let aliases = |chain: &str| {
        ty("Base2", "type Base2 = int")
            + &ty("Other", "type Other = string")
            + &ty("Named", "type Named int")
            + &ty("Chain", &format!("type Chain = {chain}"))
    };
    reported(&aliases("Base2"), &aliases("Other"), "Chain");
    reported(&aliases("int"), &aliases("Other"), "Chain");
    reported(&aliases("Base2"), &aliases("Named"), "Chain");
}

/// Asserts that the change between the two bodies is reported as one finding of the given
/// severity, whose message has `word`.
fn reported_once(old: &str, new: &str, severity: Severity, word: &str) {
    let found = findings(old, new);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, severity, "{found:?}");
    assert!(found[0].message.contains(word), "{word:?} not in {found:?}");
}

#[test]
fn an_exported_type_spelled_differently_but_identical_is_not_reported() {
    let param = |ty: &str| func("P", &format!("func P(v {ty})"));
    silent(&param("interface{}"), &param("any"));
    silent(&param("any"), &param("interface {}"));
    silent(&param("[]byte"), &param("[]uint8"));
    silent(&param("map[string]rune"), &param("map[string]int32"));
    let result = |ty: &str| func("R", &format!("func R() {ty}"));
    silent(&result("rune"), &result("int32"));
    silent(&result("[]uint8"), &result("[]byte"));
}

#[test]
fn a_field_that_became_an_alias_of_its_type_is_not_reported() {
    let holder = |t: &str| ty("Holder", &format!("type Holder struct {{\n\tF {t}\n}}"));
    let alias = ty("IntAlias", "type IntAlias = int");
    silent(&holder("int"), &(holder("IntAlias") + &alias));
    silent(&(holder("IntAlias") + &alias), &(holder("int") + &alias));
    silent(&(holder("int") + &alias), &(holder("IntAlias") + &alias));
}

#[test]
fn a_type_that_is_really_another_type_is_still_reported() {
    let param = |ty: &str| func("P", &format!("func P(v {ty})"));
    reported(&param("int"), &param("string"), "parameter v");
    reported(&param("[]byte"), &param("[]int8"), "parameter v");
    reported(
        &param("interface{}"),
        &param("interface{ M() }"),
        "parameter v",
    );
    reported(&param("any"), &param("string"), "parameter v");
    let result = |ty: &str| func("R", &format!("func R() {ty}"));
    reported(&result("rune"), &result("int64"), "now returns");
    reported(&result("byte"), &result("int8"), "now returns");
    let holder = |t: &str| ty("Holder", &format!("type Holder struct {{\n\tF {t}\n}}"));
    let alias = ty("IntAlias", "type IntAlias = string");
    reported(&holder("int"), &(holder("IntAlias") + &alias), "field F");
}

#[test]
fn a_constraint_over_several_lines_is_reported_on_one_line() {
    let old = ty("S", "type S[T fmt.Stringer] struct{}");
    let new = ty(
        "S",
        "type S[T interface {\n\tfmt.Stringer\n\tLen() int\n}] struct{}",
    );
    let found = messages(&old, &new);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("T: interface { fmt.Stringer; Len() int }"),
        "{found:?}"
    );
    assert!(!found[0].contains('\n'), "{found:?}");
}

#[test]
fn a_constraint_that_only_changed_its_layout_is_not_reported() {
    let one = ty(
        "S",
        "type S[T interface { fmt.Stringer; Len() int }] struct{}",
    );
    let many = ty(
        "S",
        "type S[T interface {\n\tfmt.Stringer\n\tLen() int\n}] struct{}",
    );
    silent(&one, &many);
}

#[test]
fn a_channel_parameter_that_became_receive_only_is_for_review() {
    let send = |ty: &str| func("Send", &format!("func Send(c {ty})"));
    for narrower in ["<-chan int", "chan<- int"] {
        reported_once(
            &send("chan int"),
            &send(narrower),
            Severity::Review,
            "can no longer be assigned to a variable of its old function type",
        );
    }
}

#[test]
fn a_receive_only_channel_result_that_became_bidirectional_is_for_review() {
    let recv = |ty: &str| func("Recv", &format!("func Recv() {ty}"));
    reported_once(
        &recv("<-chan int"),
        &recv("chan int"),
        Severity::Review,
        "now returns chan int, not <-chan int",
    );
}

#[test]
fn an_any_that_became_an_unconstrained_type_parameter_is_for_review() {
    let found = findings(
        &func("Id", "func Id(v any) any"),
        &func("Id", "func Id[T any](v T) T"),
    );
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found.iter().all(|f| f.severity == Severity::Review),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .all(|f| f.rule == "FUNCTION_VALUE_TYPE_CHANGED"),
        "{found:?}"
    );
}

#[test]
fn a_channel_change_that_breaks_a_caller_is_still_breaking() {
    let send = |ty: &str| func("Send", &format!("func Send(c {ty})"));
    let recv = |ty: &str| func("Recv", &format!("func Recv() {ty}"));
    reported_once(
        &send("<-chan int"),
        &send("chan int"),
        Severity::Breaking,
        "parameter c",
    );
    reported_once(
        &send("chan<- int"),
        &send("chan int"),
        Severity::Breaking,
        "parameter c",
    );
    reported_once(
        &send("<-chan int"),
        &send("chan<- int"),
        Severity::Breaking,
        "parameter c",
    );
    reported_once(
        &send("chan int"),
        &send("<-chan string"),
        Severity::Breaking,
        "parameter c",
    );
    reported_once(
        &send("chan int"),
        &send("chan string"),
        Severity::Breaking,
        "parameter c",
    );
    reported_once(
        &send("chan int"),
        &send("int"),
        Severity::Breaking,
        "parameter c",
    );
    reported_once(
        &recv("chan int"),
        &recv("<-chan int"),
        Severity::Breaking,
        "now returns",
    );
    reported_once(
        &recv("<-chan int"),
        &recv("chan string"),
        Severity::Breaking,
        "now returns",
    );
    reported_once(
        &recv("<-chan int"),
        &recv("<-chan string"),
        Severity::Breaking,
        "now returns",
    );
}

#[test]
fn an_any_that_became_something_else_is_still_breaking() {
    let id = |decl: &str| func("Id", decl);
    let old = id("func Id(v any) any");
    let breaking = |new: String, word: &str| {
        let found = findings(&old, &new);
        assert!(
            found
                .iter()
                .any(|f| f.severity == Severity::Breaking && f.message.contains(word)),
            "{word:?} not breaking in {found:?}"
        );
    };
    breaking(id("func Id[T comparable](v T) T"), "parameter v");
    breaking(id("func Id[T ~int](v T) T"), "parameter v");
    breaking(id("func Id(v int) any"), "parameter v");
    breaking(id("func Id(v any) int"), "now returns");
    reported(
        &id("func Id(v int) int"),
        &id("func Id[T any](v T) T"),
        "parameter v",
    );
}

#[test]
fn a_method_whose_parameter_became_receive_only_is_still_breaking() {
    let owner = ty("S", "type S struct{}");
    let send = |ty: &str| owner.clone() + &method("S", "Send", &format!("func (S) Send(c {ty})"));
    reported_once(
        &send("chan int"),
        &send("<-chan int"),
        Severity::Breaking,
        "parameter c",
    );
}

#[test]
fn a_string_constant_written_as_an_equal_concatenation_is_not_reported() {
    silent(
        &consts("const Greeting = \"hello\""),
        &consts("const Greeting = \"hel\" + \"lo\""),
    );
    silent(
        &consts("const Greeting = \"hel\" + \"lo\""),
        &consts("const Greeting = \"hello\""),
    );
}

#[test]
fn a_string_constant_whose_concatenation_differs_is_still_reported() {
    reported(
        &consts("const Greeting = \"hello\""),
        &consts("const Greeting = \"hel\" + \"p\""),
        "Greeting",
    );
    reported(
        &consts("const Greeting = \"hel\" + \"lo\""),
        &consts("const Greeting = \"world\""),
        "Greeting",
    );
}

#[test]
fn an_array_length_written_as_a_constant_of_the_same_value_is_not_reported() {
    let holder = |length: &str| {
        ty(
            "Arr",
            &format!("type Arr struct {{\n\tPts [{length}]int\n}}"),
        ) + &consts("const (\n\tThree = 3\n\tFour = 4\n)")
    };
    silent(&holder("3"), &holder("Three"));
    silent(&holder("Three"), &holder("3"));
}

#[test]
fn an_array_length_that_became_a_constant_of_another_value_is_still_reported() {
    let holder = |length: &str| {
        ty(
            "Arr",
            &format!("type Arr struct {{\n\tPts [{length}]int\n}}"),
        ) + &consts("const (\n\tThree = 3\n\tFour = 4\n)")
    };
    reported(&holder("3"), &holder("Four"), "field Pts");
    reported(&holder("Three"), &holder("Four"), "field Pts");
}

#[test]
fn a_constraint_replaced_by_a_named_interface_with_the_same_type_set_is_not_reported() {
    let inline = func("GU", "func GU[T int | string](v T)");
    let named = |set: &str| {
        func("GU", "func GU[T Either](v T)")
            + &ty("Either", &format!("type Either interface {{\n\t{set}\n}}"))
    };
    silent(&inline, &named("int | string"));
    silent(&inline, &named("string | int"));
}

#[test]
fn a_constraint_replaced_by_a_named_interface_with_another_type_set_is_still_reported() {
    let inline = func("GU", "func GU[T int | string](v T)");
    let named = |set: &str| {
        func("GU", "func GU[T Either](v T)")
            + &ty("Either", &format!("type Either interface {{\n\t{set}\n}}"))
    };
    reported(&inline, &named("int | float64"), "GU");
    reported(&inline, &named("int"), "GU");
    reported(&inline, &named("int | string | bool"), "GU");
}

#[test]
fn a_parameter_that_became_a_defined_type_over_the_old_type_is_for_review() {
    let decls = ty("Ints", "type Ints []int")
        + &ty("Callback", "type Callback func(int)")
        + &ty("Named", "type Named interface {\n\tM()\n}");
    for (old, new, name) in [
        ("[]int", "Ints", "Sl"),
        ("func(int)", "Callback", "Cb"),
        ("interface{ M() }", "Named", "Lit"),
    ] {
        reported_once(
            &func(name, &format!("func {name}(v {old})")),
            &(func(name, &format!("func {name}(v {new})")) + &decls),
            Severity::Review,
            "parameter v",
        );
    }
}

#[test]
fn a_parameter_that_became_a_defined_type_over_another_type_is_still_breaking() {
    let decls = ty("Ints", "type Ints []string")
        + &ty("Callback", "type Callback func(string)")
        + &ty("Named", "type Named interface {\n\tN()\n}");
    for (old, new, name) in [
        ("[]int", "Ints", "Sl"),
        ("func(int)", "Callback", "Cb"),
        ("interface{ M() }", "Named", "Lit"),
    ] {
        reported_once(
            &func(name, &format!("func {name}(v {old})")),
            &(func(name, &format!("func {name}(v {new})")) + &decls),
            Severity::Breaking,
            "parameter v",
        );
    }
}

#[test]
fn a_result_that_became_a_defined_type_over_the_old_type_is_still_breaking() {
    reported_once(
        &func("Sl", "func Sl() []int"),
        &(func("Sl", "func Sl() Ints") + &ty("Ints", "type Ints []int")),
        Severity::Breaking,
        "now returns",
    );
}

#[test]
fn a_type_term_removed_from_a_constraint_is_reported_and_one_added_is_not() {
    let set = |terms: &str| ty("Num", &format!("type Num interface {{\n\t{terms}\n}}"));
    reported(&set("int | float64"), &set("int"), "Num");
    reported(&set("int | float64"), &set("float64"), "Num");
    silent(&set("int"), &set("int | float64"));
}

#[test]
fn a_float_constant_written_as_an_equal_expression_is_not_reported() {
    for (old, new) in [
        ("0.5", "1.0 / 2"),
        ("1.0 / 2", "0.5"),
        ("0.5", "0.50"),
        ("2.5", "(1 + 4.0) / 2"),
        ("1.0", "0.5 + 0.5"),
    ] {
        silent(
            &consts(&format!("const Half = {old}")),
            &consts(&format!("const Half = {new}")),
        );
    }
}

#[test]
fn a_float_constant_whose_value_or_kind_differs_is_still_reported() {
    for (old, new) in [
        ("0.5", "1.0 / 3"),
        ("0.5", "1 / 2"),
        ("1.0", "1"),
        ("0.5", "0.25"),
    ] {
        reported(
            &consts(&format!("const Half = {old}")),
            &consts(&format!("const Half = {new}")),
            "Half",
        );
    }
}

#[test]
fn a_string_constant_written_as_a_raw_literal_of_the_same_text_is_not_reported() {
    for (old, new) in [
        ("\"x\"", "`x`"),
        ("`x`", "\"x\""),
        ("\"a\\\\b\"", "`a\\b`"),
        ("\"say \\\"hi\\\"\"", "`say \"hi\"`"),
        ("\"ab\"", "`a` + \"b\""),
    ] {
        silent(
            &consts(&format!("const Raw = {old}")),
            &consts(&format!("const Raw = {new}")),
        );
    }
}

#[test]
fn a_string_constant_written_as_a_raw_literal_of_other_text_is_still_reported() {
    reported(
        &consts("const Raw = \"x\""),
        &consts("const Raw = `y`"),
        "Raw",
    );
    reported(
        &consts("const Raw = \"a\\nb\""),
        &consts("const Raw = `a\\nb`"),
        "Raw",
    );
}

#[test]
fn a_constraint_written_as_an_inline_interface_of_the_same_terms_is_not_reported() {
    for (old, new) in [
        ("interface{ comparable }", "comparable"),
        ("comparable", "interface{ comparable }"),
        ("interface{ ~int | ~string }", "~int | ~string"),
        ("interface{ fmt.Stringer }", "fmt.Stringer"),
    ] {
        silent(
            &func("GC", &format!("func GC[T {old}](v T)")),
            &func("GC", &format!("func GC[T {new}](v T)")),
        );
    }
}

#[test]
fn a_constraint_written_as_an_inline_interface_of_other_terms_is_still_reported() {
    for (old, new) in [
        ("interface{ comparable }", "fmt.Stringer"),
        ("interface{ comparable }", "interface{ ~int }"),
        ("interface{ ~int | ~string }", "~int"),
        (
            "interface{ comparable }",
            "interface{ comparable; Len() int }",
        ),
    ] {
        reported(
            &func("GC", &format!("func GC[T {old}](v T)")),
            &func("GC", &format!("func GC[T {new}](v T)")),
            "GC",
        );
    }
}

#[test]
fn an_array_length_written_as_an_equal_expression_is_not_reported() {
    let grid = |length: &str| {
        ty(
            "Grid",
            &format!("type Grid struct {{\n\tCells [{length}]int\n}}"),
        )
    };
    for (old, new) in [("4", "2 * 2"), ("2 * 2", "4"), ("0x10", "1 << 4")] {
        silent(&grid(old), &grid(new));
    }
}

#[test]
fn an_array_length_written_as_an_expression_of_another_value_is_still_reported() {
    let grid = |length: &str| {
        ty(
            "Grid",
            &format!("type Grid struct {{\n\tCells [{length}]int\n}}"),
        )
    };
    reported(&grid("4"), &grid("2 * 3"), "field Cells");
    reported(&grid("2 * 2"), &grid("5"), "field Cells");
}

#[test]
fn an_embedded_pointer_that_became_an_embedded_value_is_reported_once() {
    let wrap = |embedded: &str| {
        ty("Base", "type Base struct{}")
            + &ty("Wrap", &format!("type Wrap struct {{\n\t{embedded}\n}}"))
    };
    reported_once(
        &wrap("*Base"),
        &wrap("Base"),
        Severity::Breaking,
        "field Base",
    );
    reported_once(
        &wrap("Base"),
        &wrap("*Base"),
        Severity::Breaking,
        "field Base",
    );
}

#[test]
fn an_embedded_type_that_was_removed_is_still_reported_once() {
    let wrap = |embedded: &str| {
        ty("Base", "type Base struct{}")
            + &ty("Wrap", &format!("type Wrap struct {{\n\t{embedded}\n}}"))
    };
    reported_once(&wrap("*Base"), &wrap(""), Severity::Breaking, "Base");
}
