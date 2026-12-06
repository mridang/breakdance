//! A method's parameter list on a javadoc page: types, names, varargs and parameter annotations.

use crate::common::*;
use crate::html_pages::page;
use serde_json::json;
use breakdance::languages::java::parser::adapt_html;
use breakdance::model::*;

fn method_page() -> String {
    page(
        "demo",
        "Class Lits",
        concat!(
            r#"<section class="class-description"><div class="type-signature"><span "#,
            r#"class="modifiers">public class </span><span class="element-name "#,
            r#"type-name-label">Lits</span></div></section><section class="details">"#,
            r#"<section class="method-details"><ul class="member-list"><li><section "#,
            r#"class="detail" id="m(int,java.lang.String...)"><h3>m</h3><div "#,
            r#"class="horizontal-scroll"><div class="member-signature"><span "#,
            r#"class="return-type">void</span>&nbsp;<span "#,
            r#"class="element-name">m</span><wbr><span "#,
            r#"class="parameters">(@java.lang.Deprecated final int&nbsp;n, "#,
            r#"java.lang.String...&nbsp;names)</span></div></div></section></li></ul>"#,
            r#"</section></section>"#
        ),
    )
}

#[test]
fn a_parameter_list_splits_into_types_names_and_varargs() {
    let s = adapt_html(&[method_page().as_str()]).unwrap();
    let m = get(&s, "demo.Lits#m(int,java.lang.String[])");
    let params = &m.signature.as_ref().unwrap().params;
    assert_eq!(params[0].name, "n");
    assert_eq!(params[0].ty.as_ref().unwrap().text, "int");
    assert_eq!(params[1].kind, ParamKind::Variadic);
    assert_eq!(params[1].name, "names");
    assert_eq!(params[1].ty.as_ref().unwrap().text, "java.lang.String[]");
}

#[test]
fn a_parameter_annotation_is_kept_under_its_parameter_name() {
    let s = adapt_html(&[method_page().as_str()]).unwrap();
    let m = get(&s, "demo.Lits#m(int,java.lang.String[])");
    assert_eq!(
        m.ext["param_annotations"]["n"],
        json!(["@java.lang.Deprecated"])
    );
}
