//! Unit tests for `page`, kept beside the code they check.

use super::*;

/// A dartdoc page of the `demo` package with a description, a sidebar and a main content.
fn page(desc: &str, sidebar: &str, body: &str) -> DartPage {
    DartPage::read(&format!(
        "<html><head><meta name=\"description\" content=\"{desc}\"></head><body>\
         <div class=\"package-name\">demo</div><ol><li class=\"self-crumb\">demo.dart</li></ol>\
         <div id=\"dartdoc-main-content\" data-below-sidebar=\"{sidebar}\">{body}</div>\
         </body></html>"
    ))
}

/// A class page whose one method takes a positional, an optional and a named parameter.
fn class() -> DartPage {
    let param = |ty: &str, name: &str| {
        format!(
            "<span class=\"parameter\"><span class=\"type-annotation\">{ty}</span> \
             <span class=\"parameter-name\">{name}</span></span>"
        )
    };
    page(
        "API docs for the Api class from the demo library.",
        "demo/Api-class-sidebar.html",
        &format!(
            "<h1><span class=\"kind-class\">Api</span> class \
             <span class=\"signature\">&lt;<span class=\"type-parameter\">T extends num</span>\
             &gt;</span> <a class=\"feature\">abstract</a></h1>\
             <section class=\"desc\"><p>The api.</p></section>\
             <section class=\"summary\" id=\"instance-methods\"><dl>\
             <dt id=\"load\" class=\"callable\"><span class=\"name\">load</span>\
             <span class=\"signature\">({a}, [{b}], {{{c}}})\
             <span class=\"returntype parameter\">&#8594; bool</span></span></dt>\
             <dd>Loads.<div class=\"features\"><span class=\"feature\">deprecated</span></div>\
             </dd></dl></section>",
            a = param("int", "a"),
            b = param("String?", "b"),
            c = param("Object", "c"),
        ),
    )
}

#[test]
fn each_line_is_a_doc_comment_line() {
    assert_eq!(Row::commented("one\n\ntwo"), "/// one\n///\n/// two");
}

#[test]
fn trailing_spaces_are_dropped() {
    assert_eq!(Row::commented("  x  "), "///   x");
}

#[test]
fn a_type_parameter_splits_at_its_bound() {
    assert_eq!(Row::type_param("T extends num"), ("T", Some("num")));
    assert_eq!(Row::type_param("T"), ("T", None));
}

#[test]
fn a_library_page_is_a_library() {
    let page = page(
        "API docs for the demo library.",
        "demo/",
        "<h1><span class=\"kind-library\">demo</span> library</h1>",
    );
    assert_eq!(
        (page.kind(), page.name(), page.dir()),
        (PageKind::Library, "demo", "demo")
    );
    assert_eq!(
        (page.package(), page.entry_file()),
        (Some("demo"), Some("demo.dart"))
    );
}

#[test]
fn a_class_page_is_a_declaration_named_without_its_type_parameters() {
    let page = class();
    assert_eq!(
        (page.kind(), page.name(), page.library()),
        (PageKind::Declaration("class"), "Api", "demo")
    );
    assert_eq!(page.type_params(), vec![("T", Some("num"))]);
    assert_eq!(page.features(), ["abstract"]);
    assert_eq!(page.docs().as_deref(), Some("/// The api."));
}

#[test]
fn a_member_page_names_its_owner_and_source() {
    let page = page(
        "API docs for the size property from Class Api from the demo library.",
        "demo/Api-class-sidebar.html",
        "<h1><span class=\"kind-property\">size</span> property</h1>\
         <section class=\"multi-line-signature\"><pre>int get size =&gt; 2;</pre></section>",
    );
    assert_eq!(page.kind(), PageKind::Member);
    assert_eq!(
        (page.owner(), page.member_name(), page.source()),
        ("Api", "size", "int get size => 2;")
    );
}

#[test]
fn a_row_reads_its_signature_and_badges() {
    let page = class();
    let rows = page.rows();
    let row = rows[0];
    assert_eq!(
        (row.section, row.id(), row.shown()),
        ("instance-methods", "load", "load")
    );
    assert!(row.is_deprecated() && row.has("deprecated"));
    assert_eq!(row.docs().as_deref(), Some("/// Loads."));
    assert_eq!(row.returns().map(|t| t.text()), Some("bool"));
}

#[test]
fn parameters_take_their_group_from_the_braces_before_them() {
    let page = class();
    let rows = page.rows();
    let params = rows[0].params();
    let read = params.iter().map(|p| (p.name(), p.named(), p.optional()));
    assert_eq!(
        read.collect::<Vec<_>>(),
        vec![("a", false, false), ("b", false, true), ("c", true, true)]
    );
    assert_eq!(params[1].ty().map(|t| t.text()), Some("String?"));
}

/// A page with a source link whose target is `href`.
fn linked(href: &str) -> DartPage {
    page(
        "API docs for the size property from Class Api from the demo library.",
        "demo/Api-class-sidebar.html",
        &format!(
            "<div id=\"external-links\"><a title=\"View source code\" class=\"source-link\" \
             href=\"{href}\">description</a><h1><span class=\"kind-property\">size</span> \
             property</h1></div>"
        ),
    )
}

/// A blob link gives its path, another link the file from the first `lib` directory on.
#[test]
fn a_source_link_gives_the_file_and_line() {
    let at = |href: &str| linked(href).location().map(|l| (l.file, l.line));
    let file = |line| Some(("lib/src/api.dart".to_string(), line));
    assert_eq!(
        at("https://h/o/r/blob/v1/lib/src/api.dart#L12"),
        file(Some(12))
    );
    assert_eq!(
        at("https://h/o/r/-/blob/v1/pkgs/x/lib/src/api.dart#L7-L9"),
        Some(("pkgs/x/lib/src/api.dart".to_string(), Some(7)))
    );
    assert_eq!(
        at("https://h/o/r/src/v1/lib/src/api.dart?at=v1#lines-3"),
        file(Some(3))
    );
    assert_eq!(at("https://h/o/r/blob/v1/lib/src/api.dart"), file(None));
}

/// A non-blob link outside `lib`, a link to no Dart file, and a page without a link, give no location.
#[test]
fn a_page_without_a_usable_link_has_no_location() {
    assert_eq!(
        linked("https://h/o/r/src/v1/bin/run.dart#lines-2").location(),
        None
    );
    assert_eq!(
        linked("https://h/o/r/blob/v1/lib/README.md").location(),
        None
    );
    assert_eq!(class().location(), None);
}

#[test]
/// An enum value's description shows its constructor call, read without the `const` keyword.
fn a_row_reads_the_constructor_call_of_an_enum_value() {
    let level = page(
        "API docs for the Level enum from the demo library, for the Dart programming language.",
        "demo/Level-enum-sidebar.html",
        "<h1><span class=\"kind-enum\">Level</span> enum</h1>\
         <section class=\"summary\" id=\"values\"><dl class=\"properties\">\
         <dt id=\"low\" class=\"constant\"><span class=\"name\">low</span></dt>\
         <dd><p>Low.</p><div><span class=\"signature\"><code>const Level(1)</code></span>\
         </div></dd></dl></section>",
    );
    let rows = level.rows();
    assert_eq!(rows[0].call(), Some("Level(1)"));
}

/// A class page listing the types it mixes in, as dartdoc writes the list: `Mixed-in types`.
#[test]
fn the_mixed_in_types_are_read_under_either_spelling_of_the_label() {
    let page = page(
        "API docs for the Mixed class from the demo library.",
        "demo/Mixed-class-sidebar.html",
        "<h1><span class=\"kind-class\">Mixed</span> class</h1><section><dl>\
         <dt>Mixed-in types</dt><dd><ul class=\"comma-separated clazz-relationships\">\
         <li><a href=\"../demo/Greeter-mixin.html\">Greeter</a></li>\
         <li><a href=\"../demo/Walker-mixin.html\">Walker</a></li></ul></dd></dl></section>",
    );
    for label in ["Mixed in types", "Mixed-in types"] {
        let names: Vec<String> = page
            .supers(label)
            .concat()
            .iter()
            .map(|t| t.text().to_string())
            .collect();
        assert_eq!(names, ["Greeter", "Walker"]);
    }
}

/// A class page whose one method takes the parameters, each written as the markup between its
/// `parameter` tags.
fn takes(parameters: &str) -> DartPage {
    page(
        "API docs for the Api class from the demo library.",
        "demo/Api-class-sidebar.html",
        &format!(
            "<h1><span class=\"kind-class\">Api</span> class</h1>\
             <section class=\"summary\" id=\"instance-methods\"><dl>\
             <dt id=\"takes\" class=\"callable\"><span class=\"name\">takes</span>\
             <span class=\"signature\">({parameters})\
             <span class=\"returntype parameter\">&#8594; void</span></span></dt>\
             <dd>Takes.</dd></dl></section>"
        ),
    )
}

/// The written type of every parameter of the `takes` method.
fn written(page: &DartPage) -> Vec<Option<String>> {
    let rows = page.rows();
    rows[0].params().iter().map(|p| p.written_type()).collect()
}

#[test]
fn a_parameter_of_a_function_type_is_written_with_function_and_its_list() {
    let param = "<span class=\"parameter\" id=\"takes-param-cb\"><span class=\"type-annotation\">\
                 int</span> <span class=\"parameter-name\">cb</span>()</span>";
    assert_eq!(
        written(&takes(param)),
        vec![Some("int Function()".to_string())]
    );
}

#[test]
fn a_parameter_of_a_function_type_keeps_its_own_parameters_and_nullability() {
    let param = "<span class=\"parameter\"><span class=\"type-annotation\">void</span> \
                 <span class=\"parameter-name\">cb</span>(<span class=\"parameter\">\
                 <span class=\"type-annotation\">String</span> \
                 <span class=\"parameter-name\">s</span></span>)?</span>";
    assert_eq!(
        written(&takes(param)),
        vec![Some("void Function(String s)?".to_string())]
    );
}

#[test]
fn a_parameter_that_is_no_function_keeps_its_type() {
    let param = "<span class=\"parameter\"><span class=\"type-annotation\">int</span> \
                 <span class=\"parameter-name\">cb</span></span>";
    assert_eq!(written(&takes(param)), vec![Some("int".to_string())]);
}

#[test]
fn the_target_of_an_extension_is_read_under_on() {
    let page = page(
        "API docs for the NumTools extension from the demo library.",
        "demo/NumTools-extension-sidebar.html",
        "<h1><span class=\"kind-class\">NumTools</span> extension</h1><div><dl>\
         <dt>on</dt><dd><ul class=\"comma-separated clazz-relationships\">\
         <li><a href=\"https://x/dart-core/num-class.html\">num</a></li></ul></dd></dl></div>",
    );
    let names: Vec<String> = page
        .supers("on")
        .concat()
        .iter()
        .map(|t| t.text().to_string())
        .collect();
    assert_eq!(names, ["num"]);
}
