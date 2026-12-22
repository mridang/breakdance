//! Unit tests for `item`, kept beside the code they check.

use super::*;

/// A dartdoc page of the `demo` package.
fn page(desc: &str, sidebar: &str, body: &str) -> String {
    format!(
        "<html><head><meta name=\"description\" content=\"{desc}\"></head><body>\
         <div class=\"package-name\">demo</div><ol><li class=\"self-crumb\">demo.dart</li></ol>\
         <div id=\"dartdoc-main-content\" data-below-sidebar=\"{sidebar}\">{body}</div>\
         </body></html>"
    )
}

/// A property row shown with an arrow and badges.
fn property(name: &str, arrow: &str, badges: &[&str]) -> String {
    let badges = badges
        .iter()
        .map(|b| format!("<span class=\"feature\">{b}</span>"));
    format!(
        "<dt id=\"{name}\" class=\"property\"><span class=\"name\">{name}</span>\
         <span class=\"signature\">{arrow} int</span></dt>\
         <dd>Doc.<div class=\"features\">{}</div></dd>",
        badges.collect::<String>()
    )
}

/// The page of a member of `Api` that shows the source.
fn member(name: &str, source: &str) -> String {
    page(
        &format!("API docs for the {name} property from Class Api from the demo library."),
        "demo/Api-class-sidebar.html",
        &format!(
            "<h1><span class=\"kind-property\">{name}</span> property</h1>\
             <section class=\"multi-line-signature\"><pre>{source}</pre></section>"
        ),
    )
}

/// A package of a library and the class `Api`, with the pages of two of its properties.
fn site() -> Site {
    let library = page(
        "API docs for the demo library.",
        "demo/",
        "<h1><span class=\"kind-library\">demo</span> library</h1>",
    );
    let rows = [
        property("size", "&#8594;", &["final"]),
        property("count", "&#8594;", &[]),
        property("sink", "&#8592;", &[]),
        property("mode", "&#8596;", &[]),
    ];
    let class = page(
        "API docs for the Api class from the demo library.",
        "demo/Api-class-sidebar.html",
        &format!(
            "<h1><span class=\"kind-class\">Api</span> class</h1>\
             <section class=\"summary\" id=\"instance-properties\"><dl>{}</dl></section>",
            rows.concat()
        ),
    );
    let mode = member("mode", "int get mode =&gt; 1;\nset mode(int v) {}");
    let sink = member("sink", "set sink(int items) {}");
    Site::read(&[&library, &class, &mode, &sink]).expect("the pages name a library")
}

#[test]
fn an_arrow_marks_a_property_as_a_getter_or_a_setter() {
    let site = site();
    let pages = site.declarations();
    let items = site.members(pages[0]);
    let roles = items.iter().map(|i| (i.name(), i.role));
    assert_eq!(
        roles.collect::<Vec<_>>(),
        vec![
            ("size", Role::Field),
            ("count", Role::Getter),
            ("sink", Role::Setter),
            ("mode", Role::Setter),
            ("mode", Role::Getter),
        ]
    );
}

#[test]
fn a_setter_takes_the_parameter_its_page_names() {
    let site = site();
    let pages = site.declarations();
    let items = site.members(pages[0]);
    let types = Types::new("demo", [], Default::default());
    let params = items[2].params(&types);
    assert_eq!(params[0].name, "items");
}

#[test]
fn a_pair_setter_keeps_the_getter_type() {
    let site = site();
    let pages = site.declarations();
    let items = site.members(pages[0]);
    let types = Types::new("demo", [], Default::default());
    let params = items[3].params(&types);
    assert_eq!(params[0].name, "value");
    assert_eq!(params[0].ty.as_ref().map(|t| t.text.as_str()), Some("int"));
    assert_eq!((items[3].docs(), items[4].docs().is_some()), (None, true));
}

#[test]
fn a_source_declares_a_keyword_before_a_name() {
    assert!(Source("int get size => 1;").declares("get", "size"));
    assert!(!Source("set size(int v) {}").declares("get", "size"));
}

#[test]
fn a_setter_parameter_is_the_last_word_of_its_list() {
    let source = Source("set store(Map<String, int>  items) {}");
    assert_eq!(source.setter_param("store").as_deref(), Some("items"));
}

#[test]
fn leading_annotations_are_read_with_their_arguments() {
    let source = Source("@Deprecated('use new')\n@internal\nfactory Api.named()");
    assert_eq!(
        source.annotations(),
        (
            vec!["Deprecated('use new')".into(), "internal".into()],
            true
        )
    );
}

/// A library of `demo` and the class `Api`, whose constructors are the given rows.
fn constructors_site(rows: &str) -> Site {
    let library = page(
        "API docs for the demo library.",
        "demo/",
        "<h1><span class=\"kind-library\">demo</span> library</h1>",
    );
    let class = page(
        "API docs for the Api class from the demo library.",
        "demo/Api-class-sidebar.html",
        &format!(
            "<h1><span class=\"kind-class\">Api</span> class</h1>\
             <section class=\"summary\" id=\"constructors\"><dl>{rows}</dl></section>"
        ),
    );
    Site::read(&[&library, &class]).expect("the pages name a library")
}

#[test]
fn an_unnamed_constructor_is_new_whether_its_anchor_is_the_class_or_class_new() {
    let rows = "<dt id=\"Api\" class=\"callable\"><span class=\"name\">Api</span>\
        <span class=\"signature\">Api()</span></dt><dd>Doc.</dd>\
        <dt id=\"Api.new\" class=\"callable\"><span class=\"name\">Api</span>\
        <span class=\"signature\">Api()</span></dt><dd>Doc.</dd>";
    let site = constructors_site(rows);
    let pages = site.declarations();
    let names: Vec<&str> = site.members(pages[0]).iter().map(Item::name).collect();
    assert_eq!(names, vec!["new", "new"]);
}

#[test]
fn a_named_constructor_keeps_its_name_in_either_anchor_form() {
    let rows = "<dt id=\"Api.fromJson\" class=\"callable\"><span class=\"name\">Api.fromJson</span>\
        <span class=\"signature\">Api.fromJson()</span></dt><dd>Doc.</dd>";
    let site = constructors_site(rows);
    let pages = site.declarations();
    let names: Vec<&str> = site.members(pages[0]).iter().map(Item::name).collect();
    assert_eq!(names, vec!["fromJson"]);
}

#[test]
fn an_initializer_is_the_text_after_the_name_without_the_semicolon() {
    let source = Source("static const String name =\n    'dart';");
    assert_eq!(source.initializer("name").as_deref(), Some("'dart'"));
    assert_eq!(source.initializer("other"), None);
    assert_eq!(Source("const int limit;").initializer("limit"), None);
    let longer = Source("const int maxLimit = 9;");
    assert_eq!(longer.initializer("limit"), None);
}

/// A site of the class `Api` whose getter `count` and field `size` have pages that link to `line`.
fn linked_site(line: u32) -> Site {
    let library = page(
        "API docs for the demo library.",
        "demo/",
        "<h1><span class=\"kind-library\">demo</span> library</h1>",
    );
    let rows = [property("size", "", &[]), property("count", "&#8594;", &[])];
    let class = page(
        "API docs for the Api class from the demo library.",
        "demo/Api-class-sidebar.html",
        &format!(
            "<h1><span class=\"kind-class\">Api</span> class</h1>\
             <section class=\"summary\" id=\"instance-properties\"><dl>{}</dl></section>",
            rows.concat()
        ),
    );
    let linked = |name: &str| {
        let source = if name == "count" {
            "int get count =&gt; 1;"
        } else {
            "int size;"
        };
        page(
            &format!("API docs for the {name} property from Class Api from the demo library."),
            "demo/Api-class-sidebar.html",
            &format!(
                "<a class=\"source-link\" href=\"https://h/r/lib/demo.dart#L{line}\">source</a>\
                 <h1><span class=\"kind-property\">{name}</span> property</h1>\
                 <section class=\"multi-line-signature\"><pre>{source}</pre></section>"
            ),
        )
    };
    let (size, count) = (linked("size"), linked("count"));
    Site::read(&[&library, &class, &size, &count]).expect("the pages name a library")
}

/// The line the page of the member `name` of `Api` links to, if any.
fn linked_line(site: &Site, name: &str) -> Option<u32> {
    let pages = site.declarations();
    let items = site.members(pages[0]);
    let item = items.iter().find(|i| i.name() == name)?;
    item.location().and_then(|l| l.line)
}

#[test]
fn an_accessor_linked_to_line_one_is_linked_to_its_file_only() {
    let site = linked_site(1);
    assert_eq!(linked_line(&site, "count"), None);
    let file = site.members(site.declarations()[0]);
    let count = file.iter().find(|i| i.name() == "count");
    let location = count.and_then(|i| i.location());
    assert_eq!(location.map(|l| l.file), Some("lib/demo.dart".into()));
}

#[test]
fn a_field_linked_to_line_one_and_an_accessor_linked_further_down_keep_their_lines() {
    assert_eq!(linked_line(&linked_site(1), "size"), Some(1));
    assert_eq!(linked_line(&linked_site(9), "count"), Some(9));
}
