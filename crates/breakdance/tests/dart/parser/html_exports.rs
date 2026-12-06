//! HTML exports: declarations the entry library re-exports from another library page.

use crate::common::*;

/// A page of a declaration in the library page directory `dir`, as dartdoc writes it for a
/// library that is not the entry one.
fn page_in(dir: &str, desc: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html><html><head><meta name="description" content="{desc}"></head><body>
<div class="package-name">demo_lib</div><ol><li class="self-crumb">demo_lib.dart</li></ol>
<div id="dartdoc-main-content" data-below-sidebar="{dir}/">{body}</div></body></html>"#
    )
}

/// The library page of the directory `dir`, which dartdoc writes for every library it documents.
fn library_in(dir: &str) -> String {
    page_in(
        dir,
        &format!("API docs for the {dir} library, for the Dart programming language."),
        &format!(r#"<h1><span class="kind-library">{dir}</span> library</h1>"#),
    )
}

fn class_page(dir: &str, method: &str) -> String {
    page_in(
        dir,
        &format!(
            "API docs for the ClassA class from the {dir} library, for the Dart programming \
            language."
        ),
        &format!(
            r#"<h1><span class="kind-class">ClassA</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><dl class="callables">
<dt id="{method}" class="callable"><span class="name"><a
href="../{dir}/ClassA/{method}.html">{method}</a></span><span class="signature">() <span
class="returntype parameter">&#8594; void</span></span></dt>
<dd>Member.</dd></dl></section>"#
        ),
    )
}

#[test]
fn html_declaration_re_exported_from_another_library_belongs_to_that_library() {
    let entry = library(r#"<dl><dt><a href="../types_a/ClassA-class.html">ClassA</a></dt></dl>"#);
    let s = snap(&[entry, library_in("types_a"), class_page("types_a", "run")]);
    assert!(
        s.symbols
            .iter()
            .any(|x| x.id == "package:demo_lib/types_a.dart#ClassA.run")
    );
}

#[test]
fn html_same_named_class_of_another_library_keeps_its_own_id() {
    let entry = library(r#"<dl><dt><a href="../types_a/ClassA-class.html">ClassA</a></dt></dl>"#);
    let s = snap(&[
        entry,
        library_in("types_a"),
        class_page("types_a", "run"),
        library_in("dup_a"),
        class_page("dup_a", "stop"),
    ]);
    assert!(
        s.symbols
            .iter()
            .any(|x| x.id == "package:demo_lib/dup_a.dart#ClassA.stop")
    );
    assert!(
        s.symbols
            .iter()
            .all(|x| x.id != "package:demo_lib/demo_lib.dart#ClassA.stop")
    );
}
