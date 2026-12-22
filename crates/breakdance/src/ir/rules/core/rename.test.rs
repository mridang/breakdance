//! Unit tests for `rename`, kept beside the code they check.

use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::symbol::Symbol;

/// Parameters as `(name, kind)`, or renames as `(old name, new name)`.
type Pairs<'a> = &'a [(&'a str, &'a str)];

fn callable(params: Pairs<'_>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "f".into(),
        name: "f".into(),
        kind: None,
        source_kind: "method".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let params = params
        .iter()
        .zip(0..)
        .map(|((name, kind), at)| {
            Param::new(at, name.to_string(), None).with_passing(false, kind.to_string(), None)
        })
        .collect();
    Symbol::new(row, Some(None), false, params)
}

#[test]
fn a_keyword_is_renamed_only_when_a_new_name_takes_its_position() {
    const KEY: &str = "keyword_only";
    const POS: &str = "positional";
    let cases: [(Pairs, Pairs, Pairs); 6] = [
        (&[("a", KEY)], &[("b", KEY)], &[("a", "b")]),
        (
            &[("a", KEY), ("c", KEY)],
            &[("a", KEY), ("d", KEY)],
            &[("c", "d")],
        ),
        (&[("a", KEY), ("b", KEY)], &[("b", KEY)], &[]),
        (&[("a", KEY)], &[("a", KEY), ("b", KEY)], &[]),
        (&[("a", KEY)], &[("b", POS)], &[("a", "b")]),
        (&[("a", POS)], &[("b", POS)], &[]),
    ];
    for (before, after, expected) in cases {
        let (old, new) = (callable(before), callable(after));
        let renamed: Vec<(&str, &str)> = SymbolPair {
            old: &old,
            new: &new,
        }
        .renamed_keywords()
        .into_iter()
        .map(|(from, to)| (from.name(), to.name()))
        .collect();
        assert_eq!(renamed, expected, "{before:?} to {after:?}");
    }
}
