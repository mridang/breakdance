//! Unit tests for the type parameter names, kept beside the code they check.

use super::*;

/// The names of a scope.
fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

#[test]
fn a_renamed_type_parameter_reads_the_same() {
    let old = canonical("func(T) U", &names(&["T", "U"]));
    let new = canonical("func(A) B", &names(&["A", "B"]));
    assert_eq!(old, new);
    assert_eq!(old, "func($0) $1");
}

#[test]
fn swapped_type_parameters_read_differently() {
    let old = canonical("func(T) U", &names(&["T", "U"]));
    let new = canonical("func(T) U", &names(&["U", "T"]));
    assert_ne!(old, new);
}

#[test]
fn a_qualified_name_is_not_a_type_parameter() {
    let text = "map[string]ex.com/m/p.T";
    assert_eq!(canonical(text, &names(&["T", "p", "m"])), text);
}

#[test]
fn a_type_parameter_inside_a_generic_argument_is_replaced() {
    let text = "ex.com/m/p.Ring[T]";
    assert_eq!(canonical(text, &names(&["T"])), "ex.com/m/p.Ring[$0]");
}

#[test]
fn a_longer_name_that_starts_like_a_type_parameter_stays() {
    assert_eq!(canonical("Time", &names(&["T"])), "Time");
}

#[test]
fn the_arguments_of_a_receiver_are_its_type_parameters() {
    assert_eq!(arguments("*ex.com/m/p.Ring[E]"), ["E"]);
    assert_eq!(arguments("ex.com/m/p.Pair[K, V]"), ["K", "V"]);
    assert!(arguments("ex.com/m/p.Plain").is_empty());
}

#[test]
fn the_spellings_of_one_type_read_the_same() {
    let none = names(&[]);
    assert_eq!(canonical("interface{}", &none), canonical("any", &none));
    assert_eq!(canonical("interface {}", &none), "any");
    assert_eq!(canonical("[]byte", &none), canonical("[]uint8", &none));
    assert_eq!(canonical("map[string]rune", &none), "map[string]int32");
}

#[test]
fn a_qualified_or_type_parameter_name_is_not_a_spelling_of_a_predeclared_type() {
    assert_eq!(canonical("ex.com/m/p.byte", &names(&[])), "ex.com/m/p.byte");
    assert_eq!(canonical("rune", &names(&["rune"])), "$0");
    assert_ne!(
        canonical("[]byte", &names(&[])),
        canonical("[]int8", &names(&[]))
    );
}

/// A side that declares `m.Alias` as an alias of `int`, and `m.Defined` as a defined type of it.
fn aliases() -> Side {
    use crate::ir::rules::core::query::symbol_row::SymbolRow;
    use crate::ir::rules::core::shape::Shape;
    use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
    let declared = |name: &str, word: &str| {
        let row = SymbolRow {
            id: 1,
            qualified: format!("m.{name}"),
            name: name.into(),
            kind: None,
            source_kind: "type_alias".into(),
            visibility: Some("public".into()),
            internal: false,
            deprecated: false,
            parent_id: None,
            parent_name: None,
            value: None,
            type_text: Some("int".into()),
            file: None,
            line: None,
        };
        let words = BTreeSet::from([word.to_string()]);
        let shape = Shape::new(words, Vec::new(), Vec::new(), BTreeMap::new());
        Symbol::new(row, Some(None), false, Vec::new()).with_shape(shape)
    };
    let symbols = vec![declared("Alias", "alias"), declared("Defined", "defined")];
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

#[test]
fn an_alias_reads_as_the_type_it_stands_for_and_a_defined_type_does_not() {
    let side = aliases();
    assert_eq!(unaliased(&side, "[]m.Alias"), "[]int");
    assert_eq!(unaliased(&side, "map[string]m.Alias"), "map[string]int");
    assert_eq!(unaliased(&side, "[]m.Defined"), "[]m.Defined");
    assert_eq!(unaliased(&side, "<-chan m.Alias"), "<-chan int");
}

#[test]
fn an_array_length_expression_reads_as_its_value() {
    assert_eq!(folded_lengths("[2 * 2]int"), "[4]int");
    assert_eq!(folded_lengths("[4]int"), "[4]int");
    assert_eq!(
        folded_lengths("map[string][1 << 3]int"),
        "map[string][8]int"
    );
    assert_eq!(folded_lengths("[2 * 2][3 + 1]int"), "[4][4]int");
    assert_eq!(folded_lengths("[]int"), "[]int");
    assert_eq!(folded_lengths("Pair[int, string]"), "Pair[int, string]");
    assert_eq!(folded_lengths("[N * 2]int"), "[N * 2]int");
    assert_ne!(folded_lengths("[2 * 3]int"), folded_lengths("[4]int"));
}

#[test]
fn an_inline_interface_of_one_line_of_terms_is_its_terms() {
    assert_eq!(inline_terms("interface{ comparable }"), Some("comparable"));
    assert_eq!(
        inline_terms("interface { ~int | ~string }"),
        Some("~int | ~string")
    );
    assert_eq!(inline_terms("interface{}"), None);
    assert_eq!(inline_terms("interface{ comparable; int }"), None);
    assert_eq!(inline_terms("interface{ Len() int }"), None);
    assert_eq!(inline_terms("comparable"), None);
}
