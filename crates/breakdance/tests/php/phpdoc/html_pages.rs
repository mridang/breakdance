//! HTML pages: name collisions and input errors.

use super::*;

#[test]
fn html_namespace_collision_keeps_full_names() {
    let a = class_page("N1-C", "class", "");
    let b = class_page("N4-C", "class", "");
    let s = adapt_html(&[&a, &b]).unwrap();
    let ids: Vec<&str> = s.symbols.iter().map(|x| x.id.as_str()).collect();
    assert!(ids.contains(&"N1\\C") && ids.contains(&"N4\\C"), "{ids:?}");
    assert!(
        !s.unresolved
            .iter()
            .any(|u| u.reason.contains("duplicate class"))
    );
}

#[test]
fn html_file_page_without_functions_adds_nothing() {
    let class = class_page("Demo-Lib-X", "class", "");
    let file = concat!(
        r#"<html><body><article class="phpdocumentor-element -file">"#,
        r#"<h2>test.php</h2></article></body></html>"#
    );
    let s = adapt_html(&[&class, file]).unwrap();
    assert!(s.symbols.iter().any(|x| x.id == "Demo\\Lib\\X"));
}

#[test]
fn html_input_errors_when_it_cannot_name_or_read_a_class() {
    assert!(adapt_html(&[]).is_err());
    assert!(adapt_html(&["<html><body></body></html>"]).is_err());
    let no_article = r#"<a class="headerlink" href="classes/Demo-Lib-X.html#toc">x</a>"#;
    assert!(adapt_html(&[no_article]).is_err());
}
