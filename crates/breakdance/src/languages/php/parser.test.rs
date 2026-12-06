//! Unit tests for `parser`, kept beside the code they check.

use super::*;

/// A class page of `Demo\C` with one method-less class article.
const CLASS: &str = r#"<html><body><article class="phpdocumentor-element -class"><p
class="phpdocumentor-summary">The class.</p><a href="classes/Demo-C.html" class="headerlink"></a
></article></body></html>"#;

/// A class article with no heading link, so its class cannot be named.
const UNNAMED_CLASS: &str = r#"<html><body><article class="phpdocumentor-element -class"><p
class="phpdocumentor-summary">The class.</p></article></body></html>"#;

/// The `index.html` landing page: a header and links, with no article.
const INDEX: &str = r#"<html><body><header class="phpdocumentor-header"><h1
class="phpdocumentor-title"><a href="" class="phpdocumentor-title__link">Documentation</a></h1>
</header></body></html>"#;

/// A `graphs/classes.html` page: an empty graph, with no article.
const GRAPH: &str =
    r#"<html><body><div class="phpdocumentor-graph"><svg></svg></div></body></html>"#;

/// An `indices/files.html` page: a list of file links, with no article.
const INDICES: &str = r#"<html><body><h1 class="phpdocumentor-title">Files</h1><ul><li><a
href="files/src-c.html">src/C.php</a></li></ul></body></html>"#;

/// A `namespaces/*.html` page: its namespace article, which is neither a class nor a function.
const NAMESPACE: &str = r#"<html><body><article class="phpdocumentor-element -namespace"><h4
class="phpdocumentor-element__name">Demo</h4><a href="namespaces/demo.html" class="headerlink"></a
></article></body></html>"#;

/// A `packages/*.html` page: its package article, which is neither a class nor a function.
const PACKAGE: &str = r#"<html><body><article class="phpdocumentor-element -package"><h4
class="phpdocumentor-element__name">Application</h4><a href="packages/application.html"
class="headerlink"></a></article></body></html>"#;

/// A `reports/errors.html` page: a table of problems, with no article.
const REPORT: &str = r#"<html><body><h1 class="phpdocumentor-title">Errors</h1><table
class="phpdocumentor-table"></table></body></html>"#;

#[test]
fn each_index_page_adds_no_symbol_beside_a_class_page() {
    let class_only = adapt_html(&[CLASS]).expect("the class page reads");
    let pages = [INDEX, GRAPH, INDICES, NAMESPACE, PACKAGE, REPORT];
    for page in pages {
        let snapshot = adapt_html(&[CLASS, page]).expect("an index page is skipped");
        assert_eq!(snapshot.symbols, class_only.symbols);
    }
}

#[test]
fn input_of_index_pages_alone_has_no_class_or_file_page() {
    let error = adapt_html(&[INDEX, GRAPH, REPORT]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "php HTML input needs at least one class or file page"
    );
}

#[test]
fn a_class_page_that_cannot_be_named_is_still_refused_beside_index_pages() {
    let error = adapt_html(&[INDEX, UNNAMED_CLASS]).unwrap_err();
    assert!(format!("{error:#}").contains("no classes/<Ns-Cls>.html heading anchor"));
    assert!(error.to_string().contains("php HTML page 2"));
}
