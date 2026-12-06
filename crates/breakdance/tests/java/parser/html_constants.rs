//! Constant values read from `constant-values.html`, with the literal undone to the dump spelling.

use crate::common::*;
use crate::html_pages::page;
use breakdance::languages::java::parser::adapt_html;

fn lits_class() -> String {
    let fields: String = [
        ("S", "String"),
        ("F", "float"),
        ("C", "char"),
        ("I", "int"),
        ("L", "long"),
    ]
    .iter()
    .map(|(n, t)| {
        format!(
            r#"<section class="detail" id="{n}"><h3>{n}</h3><div class="horizontal-scroll"><div
                class="member-signature"><span
                class="modifiers">public static final</span>&nbsp;<span
                class="return-type">{t}</span>&nbsp;<span
                class="element-name">{n}</span></div></div></section>"#
        )
    })
    .collect();
    page(
        "demo",
        "Class Lits",
        &format!(
            r#"<section class="class-description"><div class="type-signature"><span
            class="modifiers">public class </span><span
            class="element-name type-name-label">Lits</span></div></section><section
            class="details"><section class="field-details"><ul
            class="member-list"><li>{fields}</li></ul></section></section>"#
        ),
    )
}

fn lits_constants() -> String {
    let rows = [
        ("S", "String", r#""a\"b""#),
        ("F", "float", "1.5f"),
        ("C", "char", "'c'"),
        ("I", "int", "-7"),
        ("L", "long", "10L"),
    ];
    let cells: String = rows
        .iter()
        .map(|(n, t, raw)| {
            format!(
                r#"<div class="col-first"><code
                id="demo.Lits.{n}">public&nbsp;static&nbsp;final&nbsp;{t}</code></div><div
                class="col-second"><code>{n}</code></div><div
                class="col-last"><code>{raw}</code></div>"#
            )
        })
        .collect();
    format!(
        r#"<html><body><main><section class="constants-summary" id="demo"><h2>demo.*</h2><div
        class="summary-table three-column-summary"><div
        class="table-header col-first">Modifier and Type</div><div
        class="table-header col-second">Constant Field</div><div
        class="table-header col-last">Value</div>{cells}</div></section></main></body></html>"#
    )
}

#[test]
fn a_constant_page_undoes_the_source_literal_to_the_dump_spelling() {
    let s = adapt_html(&[lits_class().as_str(), lits_constants().as_str()]).unwrap();
    let value = |n: &str| get(&s, &format!("demo.Lits#{n}")).value.clone();
    assert_eq!(value("S").as_deref(), Some("a\"b"));
    assert_eq!(value("F").as_deref(), Some("1.5"));
    assert_eq!(value("C").as_deref(), Some("c"));
    assert_eq!(value("I").as_deref(), Some("-7"));
    assert_eq!(value("L").as_deref(), Some("10"));
}
