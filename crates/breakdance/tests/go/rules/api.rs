//! Public API breakage rules: rule order, removed and added parameters, and added interface
//! methods.

use super::interfaces::package_page;
use super::*;
use crate::common::html_findings;
use breakdance::ir::rule::Severity;

#[test]
fn the_rules_are_the_apidiff_breakages_in_order() {
    let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    assert_eq!(
        ids,
        [
            "OBJECT_DECLARATION_REMOVED",
            "OBJECT_KIND_CHANGED",
            "MEMBER_TYPE_CHANGED",
            "CONSTANT_VALUE_CHANGED",
            "PARAMETER_TYPE_CHANGED",
            "PARAMETER_DECLARATION_REMOVED",
            "PARAMETER_REQUIRED_ADDED",
            "PARAMETER_VARIADIC_ADDED",
            "RETURN_TYPE_CHANGED",
            "FUNCTION_VALUE_TYPE_CHANGED",
            "TYPE_INTERFACE_REMOVED",
            "INTERFACE_METHOD_ADDED",
            "INTERFACE_TYPE_SET_NARROWED",
            "TYPE_DEFINITION_BECAME_ALIAS",
            "STRUCT_UNKEYED_FIELD_ADDED",
            "STRUCT_NOT_COMPARABLE",
            "STRUCT_TAG_NAME_CHANGED",
            "PROMOTED_FIELD_AMBIGUOUS",
        ]
    );
}

#[test]
fn a_parameter_dropped_from_a_public_function_is_flagged() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int"), ("b", "string")],
        None,
    )]);
    let new = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let findings = run("PARAMETER_DECLARATION_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The parameter b of the function F was removed. Calls that pass it fail."
    );
}

#[test]
fn a_parameter_added_to_a_public_function_is_flagged_as_required() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let new = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int"), ("b", "string")],
        None,
    )]);
    let findings = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The function F has a new parameter b. Calls written for the old signature can fail."
    );
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn an_exported_method_added_to_a_public_interface_is_flagged() {
    let interface = |methods: &[&str]| {
        let mut out = vec![make_symbol(
            "example.com/lib.I",
            Kind::Interface,
            Some("example.com/lib"),
        )];
        for m in methods {
            out.push(make_symbol(
                &format!("example.com/lib.I.{m}"),
                Kind::Method,
                Some("example.com/lib.I"),
            ));
        }
        out
    };
    let old = make_snapshot(interface(&["M"]));
    let new = make_snapshot(interface(&["M", "N"]));
    let findings = run("INTERFACE_METHOD_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "example.com/lib.I");
    assert_eq!(
        findings[0].message,
        "example.com/lib.I now requires the method N. Every implementation must add it."
    );
}

/// A type parameter whose constraint widens from `comparable` to `any` keeps every caller working,
/// so it is not flagged.
#[test]
fn a_widened_type_parameter_constraint_is_not_flagged() {
    let page = |constraint: &str| {
        package_page(
            "example.com/apidiff_generic",
            &format!(
                r##"<h3 id="Pick" data-kind="function"><span>func Pick</span></h3>
<div class="Documentation-declaration"><pre>func Pick[T {constraint}](xs []T) T</pre></div>"##
            ),
        )
    };
    let findings = html_findings(&[&page("comparable")], &[&page("any")]);
    assert!(
        findings.iter().all(|f| f.severity != Severity::Breaking),
        "{findings:?}"
    );
}

/// A type parameter whose constraint narrows from `any` to `comparable` still breaks its callers.
#[test]
fn a_narrowed_type_parameter_constraint_is_flagged() {
    let page = |constraint: &str| {
        package_page(
            "example.com/apidiff_generic",
            &format!(
                r##"<h3 id="Pick" data-kind="function"><span>func Pick</span></h3>
<div class="Documentation-declaration"><pre>func Pick[T {constraint}](xs []T) T</pre></div>"##
            ),
        )
    };
    let findings = html_findings(&[&page("any")], &[&page("comparable")]);
    assert!(
        findings.iter().any(|f| f.severity == Severity::Breaking),
        "{findings:?}"
    );
}

/// The struct `Item` of `example.com/apidiff_struct` with the given fields, as the page shows them.
fn struct_page(fields: &str) -> String {
    package_page(
        "example.com/apidiff_struct",
        &format!(
            r##"<h3 id="Item" data-kind="type"><span>type Item</span></h3>
<div class="Documentation-declaration"><pre>type Item struct {{
{fields}}}</pre></div>"##
        ),
    )
}

/// A struct whose fields are all exported gains an exported field, so a literal that lists the
/// fields by position no longer compiles. The Go 1 promise excludes unkeyed literals, so it is
/// for review.
#[test]
fn an_exported_field_added_to_a_struct_of_exported_fields_is_flagged() {
    let old = struct_page(
        "<span id=\"Item.Title\" data-kind=\"field\">\tTitle <a href=\"/builtin#string\">string</a>\n</span>",
    );
    let new = struct_page(
        "<span id=\"Item.Title\" data-kind=\"field\">\tTitle <a href=\"/builtin#string\">string</a>\n</span>\
         <span id=\"Item.Score\" data-kind=\"field\">\tScore <a href=\"/builtin#int\">int</a>\n</span>",
    );
    let findings = html_findings(&[&old], &[&new]);
    assert!(
        findings.iter().any(|f| f.rule == "STRUCT_UNKEYED_FIELD_ADDED"
            && f.severity == Severity::Review
            && f.message == "example.com/apidiff_struct.Item has a new field Score. Code that matches or builds every member fails."),
        "{findings:?}"
    );
}

/// A struct with an unexported field, or with no fields, cannot be built by position outside its
/// package, so an exported field added to it breaks nothing.
#[test]
fn an_exported_field_added_to_a_struct_that_cannot_be_built_by_position_is_not_flagged() {
    let unexported = struct_page(
        "<span id=\"Item.id\" data-kind=\"field\">\tid <a href=\"/builtin#int\">int</a>\n</span>",
    );
    let unexported_new = struct_page(
        "<span id=\"Item.id\" data-kind=\"field\">\tid <a href=\"/builtin#int\">int</a>\n</span>\
         <span id=\"Item.Name\" data-kind=\"field\">\tName <a href=\"/builtin#string\">string</a>\n</span>",
    );
    let empty = struct_page("");
    let empty_new = struct_page(
        "<span id=\"Item.Name\" data-kind=\"field\">\tName <a href=\"/builtin#string\">string</a>\n</span>",
    );
    for (old, new) in [(&unexported, &unexported_new), (&empty, &empty_new)] {
        let findings = html_findings(&[old], &[new]);
        assert!(
            findings
                .iter()
                .all(|f| f.rule != "STRUCT_UNKEYED_FIELD_ADDED"),
            "{findings:?}"
        );
    }
}

/// A struct that gains a field of a slice type can no longer be compared with `==`, so every caller
/// that compares it stops compiling. It is breaking.
#[test]
fn a_struct_that_gains_an_incomparable_field_is_flagged() {
    let old = struct_page(
        "<span id=\"Item.Key\" data-kind=\"field\">\tKey <a href=\"/builtin#string\">string</a>\n</span>",
    );
    let new = struct_page(
        "<span id=\"Item.Key\" data-kind=\"field\">\tKey <a href=\"/builtin#string\">string</a>\n</span>\
         <span id=\"Item.Tags\" data-kind=\"field\">\tTags []<a href=\"/builtin#string\">string</a>\n</span>",
    );
    let findings = html_findings(&[&old], &[&new]);
    assert!(
        findings.iter().any(|f| f.rule == "STRUCT_NOT_COMPARABLE"
            && f.severity == Severity::Breaking
            && f.message
                == "The struct Item can no longer be compared. Code that compares values fails."),
        "{findings:?}"
    );
}

/// A struct that stays comparable when it gains a field of a comparable type is not flagged.
#[test]
fn a_struct_that_gains_a_comparable_field_is_not_flagged_as_incomparable() {
    let old = struct_page(
        "<span id=\"Item.Key\" data-kind=\"field\">\tKey <a href=\"/builtin#string\">string</a>\n</span>",
    );
    let new = struct_page(
        "<span id=\"Item.Key\" data-kind=\"field\">\tKey <a href=\"/builtin#string\">string</a>\n</span>\
         <span id=\"Item.Count\" data-kind=\"field\">\tCount <a href=\"/builtin#int\">int</a>\n</span>",
    );
    let findings = html_findings(&[&old], &[&new]);
    assert!(
        findings.iter().all(|f| f.rule != "STRUCT_NOT_COMPARABLE"),
        "{findings:?}"
    );
}

/// The package `example.com/apidiff_promoted`: `Base` and `Extra` both have a field `Name`, and
/// `Tag` embeds `Base`, and also `Extra` when `both` is set.
fn promoted_page(both: bool) -> String {
    let extra = if both {
        "<span id=\"Tag.Extra\" data-kind=\"field\">\t<a href=\"#Extra\">Extra</a>\n</span>"
    } else {
        ""
    };
    package_page(
        "example.com/apidiff_promoted",
        &format!(
            r##"<div class="Documentation-type">
<h4 tabindex="-1" id="Base" data-kind="type"><span>type Base</span></h4>
<div class="Documentation-declaration"><pre>type Base struct {{
<span id="Base.Name" data-kind="field">	Name <a href="/builtin#string">string</a>
</span>}}</pre></div>
</div>
<div class="Documentation-type">
<h4 tabindex="-1" id="Extra" data-kind="type"><span>type Extra</span></h4>
<div class="Documentation-declaration"><pre>type Extra struct {{
<span id="Extra.Name" data-kind="field">	Name <a href="/builtin#int">int</a>
</span>}}</pre></div>
</div>
<div class="Documentation-type">
<h4 tabindex="-1" id="Tag" data-kind="type"><span>type Tag</span></h4>
<div class="Documentation-declaration"><pre>type Tag struct {{
<span id="Tag.Key" data-kind="field">	Key <a href="/builtin#string">string</a>
</span><span id="Tag.Base" data-kind="field">	<a href="#Base">Base</a>
</span>{extra}}}</pre></div>
</div>"##
        ),
    )
}

/// A struct that embeds a second type with a field of the same name as the first one's field makes
/// that name ambiguous, so `t.Name` no longer compiles. It is breaking.
#[test]
fn a_promoted_field_that_two_embedded_types_share_is_flagged_as_ambiguous() {
    let findings = html_findings(&[&promoted_page(false)], &[&promoted_page(true)]);
    assert!(
        findings.iter().any(|f| f.rule == "PROMOTED_FIELD_AMBIGUOUS"
            && f.severity == Severity::Breaking
            && f.message
                == "example.com/apidiff_promoted.Tag now has two members named Name. Code that uses the name fails."),
        "{findings:?}"
    );
}

/// A field whose `json` name changes is read and written under a different key, so a document that
/// uses the old key is ignored. It is breaking.
#[test]
fn a_renamed_json_tag_on_a_public_field_is_flagged() {
    let old = struct_page(
        r##"<span id="Item.FrameOptions" data-kind="field">	FrameOptions <a href="/builtin#string">string</a> `json:"x-frame-options,omitempty"`
</span>"##,
    );
    let new = struct_page(
        r##"<span id="Item.FrameOptions" data-kind="field">	FrameOptions <a href="/builtin#string">string</a> `json:"frame-options,omitempty"`
</span>"##,
    );
    let findings = html_findings(&[&old], &[&new]);
    assert!(
        findings.iter().any(|f| f.rule == "STRUCT_TAG_NAME_CHANGED"
            && f.severity == Severity::Breaking
            && f.message
                == "The field FrameOptions was renamed from x-frame-options to frame-options. Code that uses the old name fails."),
        "{findings:?}"
    );
}

/// Changing only the options of a tag keeps the name, so nothing that reads the field breaks.
#[test]
fn a_tag_option_change_alone_is_not_flagged() {
    let old = struct_page(
        r##"<span id="Item.Title" data-kind="field">	Title <a href="/builtin#string">string</a> `json:"title"`
</span>"##,
    );
    let new = struct_page(
        r##"<span id="Item.Title" data-kind="field">	Title <a href="/builtin#string">string</a> `json:"title,omitempty"`
</span>"##,
    );
    let findings = html_findings(&[&old], &[&new]);
    assert!(
        findings.iter().all(|f| f.rule != "STRUCT_TAG_NAME_CHANGED"),
        "{findings:?}"
    );
}

#[test]
fn removed_parameters_report_every_name_that_was_dropped() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int"), ("b", "string"), ("c", "bool")],
        None,
    )]);
    let new = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let facts = &run("PARAMETER_DECLARATION_REMOVED", &old, &new)[0].facts;
    assert_eq!(facts.code, Code::ParameterRemoved);
    assert_eq!(facts.kind, "function");
    assert_eq!(facts.name, "F");
    assert_eq!(facts.parameter.as_deref(), Some("b, c"));
}

#[test]
fn an_added_required_parameter_reports_its_name_as_the_parameter() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let new = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int"), ("b", "string")],
        None,
    )]);
    let facts = &run("PARAMETER_REQUIRED_ADDED", &old, &new)[0].facts;
    assert_eq!(facts.code, Code::ParameterAdded);
    assert_eq!(facts.kind, "function");
    assert_eq!(facts.name, "F");
    assert_eq!(facts.parameter.as_deref(), Some("b"));
}

#[test]
fn an_added_exported_field_reports_the_struct_as_owner_and_the_field_as_member() {
    let old = struct_page(
        "<span id=\"Item.Title\" data-kind=\"field\">\tTitle <a href=\"/builtin#string\">string</a>\n</span>",
    );
    let new = struct_page(
        "<span id=\"Item.Title\" data-kind=\"field\">\tTitle <a href=\"/builtin#string\">string</a>\n</span>\
         <span id=\"Item.Score\" data-kind=\"field\">\tScore <a href=\"/builtin#int\">int</a>\n</span>",
    );
    let findings = html_findings(&[&old], &[&new]);
    let facts = &findings
        .iter()
        .find(|f| f.rule == "STRUCT_UNKEYED_FIELD_ADDED")
        .unwrap()
        .facts;
    assert_eq!(facts.code, Code::MemberAdded);
    assert_eq!(
        facts.owner.as_deref(),
        Some("example.com/apidiff_struct.Item")
    );
    assert_eq!(facts.kind, "field");
    assert_eq!(facts.name, "Score");
}

#[test]
fn a_struct_that_gains_an_incomparable_field_reports_comparable_as_the_removed_modifier() {
    let old = struct_page(
        "<span id=\"Item.Key\" data-kind=\"field\">\tKey <a href=\"/builtin#string\">string</a>\n</span>",
    );
    let new = struct_page(
        "<span id=\"Item.Key\" data-kind=\"field\">\tKey <a href=\"/builtin#string\">string</a>\n</span>\
         <span id=\"Item.Tags\" data-kind=\"field\">\tTags []<a href=\"/builtin#string\">string</a>\n</span>",
    );
    let findings = html_findings(&[&old], &[&new]);
    let facts = &findings
        .iter()
        .find(|f| f.rule == "STRUCT_NOT_COMPARABLE")
        .unwrap()
        .facts;
    assert_eq!(facts.code, Code::ModifierRemoved);
    assert_eq!(facts.modifier.as_deref(), Some("comparable"));
    assert_eq!(facts.kind, "struct");
    assert_eq!(facts.name, "Item");
}

#[test]
fn a_renamed_json_tag_reports_the_old_and_new_wire_names() {
    let old = struct_page(
        r##"<span id="Item.FrameOptions" data-kind="field">	FrameOptions <a href="/builtin#string">string</a> `json:"x-frame-options,omitempty"`
</span>"##,
    );
    let new = struct_page(
        r##"<span id="Item.FrameOptions" data-kind="field">	FrameOptions <a href="/builtin#string">string</a> `json:"frame-options,omitempty"`
</span>"##,
    );
    let findings = html_findings(&[&old], &[&new]);
    let facts = &findings
        .iter()
        .find(|f| f.rule == "STRUCT_TAG_NAME_CHANGED")
        .unwrap()
        .facts;
    assert_eq!(facts.code, Code::DeclarationRenamed);
    assert_eq!(facts.kind, "field");
    assert_eq!(facts.name, "FrameOptions");
    assert_eq!(facts.before.as_deref(), Some("x-frame-options"));
    assert_eq!(facts.after.as_deref(), Some("frame-options"));
}

#[test]
fn a_json_tag_that_takes_the_field_out_reports_a_removed_declaration() {
    let old = struct_page(
        r##"<span id="Item.FrameOptions" data-kind="field">	FrameOptions <a href="/builtin#string">string</a> `json:"x-frame-options,omitempty"`
</span>"##,
    );
    let new = struct_page(
        r##"<span id="Item.FrameOptions" data-kind="field">	FrameOptions <a href="/builtin#string">string</a> `json:"-"`
</span>"##,
    );
    let findings = html_findings(&[&old], &[&new]);
    let facts = &findings
        .iter()
        .find(|f| f.rule == "STRUCT_TAG_NAME_CHANGED")
        .unwrap()
        .facts;
    assert_eq!(facts.code, Code::DeclarationRemoved);
    assert_eq!(facts.before.as_deref(), Some("x-frame-options"));
    assert_eq!(facts.after, None);
}

#[test]
fn a_promoted_field_that_becomes_ambiguous_reports_the_struct_as_owner() {
    let findings = html_findings(&[&promoted_page(false)], &[&promoted_page(true)]);
    let facts = &findings
        .iter()
        .find(|f| f.rule == "PROMOTED_FIELD_AMBIGUOUS")
        .unwrap()
        .facts;
    assert_eq!(facts.code, Code::MemberMadeAmbiguous);
    assert_eq!(
        facts.owner.as_deref(),
        Some("example.com/apidiff_promoted.Tag")
    );
    assert_eq!(facts.kind, "field");
    assert_eq!(facts.name, "Name");
}

#[test]
fn the_namespace_of_a_symbol_is_its_package_path() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let new = make_snapshot(vec![make_function("example.com/lib.F", &[], None)]);
    let facts = &run("PARAMETER_DECLARATION_REMOVED", &old, &new)[0].facts;
    assert_eq!(facts.namespace.as_deref(), Some("example.com/lib"));
    assert_eq!(facts.package.as_deref(), Some("example.com/lib"));
}

/// The page of `example.com/apidiff_recv`: the interface `Maker` with `Make`, and the defined type
/// `ErrCode` with `Error` on the given receiver, and `Make` when `make` is set.
fn errcode_page(receiver: &str, make: bool) -> String {
    let make = if make {
        r##"<div class="Documentation-typeMethod">
<h4 id="ErrCode.Make" data-kind="method"><span>func (e <a href="#ErrCode">ErrCode</a>) Make</span></h4>
<div class="Documentation-declaration"><pre>func (e <a href="#ErrCode">ErrCode</a>) Make()</pre></div>
</div>"##
    } else {
        ""
    };
    package_page(
        "example.com/apidiff_recv",
        &format!(
            r##"<h3 id="Maker" data-kind="type"><span>type Maker</span></h3>
<div class="Documentation-declaration"><pre>type Maker interface {{
<span id="Maker.Make" data-kind="method">	Make()
</span>}}</pre></div>
<h3 id="ErrCode" data-kind="type"><span>type ErrCode</span></h3>
<div class="Documentation-declaration"><pre>type ErrCode <a href="/builtin#int">int</a></pre></div>
<div class="Documentation-typeMethod">
<h4 id="ErrCode.Error" data-kind="method"><span>func ({receiver}) Error</span></h4>
<div class="Documentation-declaration"><pre>func ({receiver}) Error() <a href="/builtin#string">string</a></pre></div>
</div>{make}"##
        ),
    )
}

/// A defined type that stops implementing an interface is reported on the type, and its method that
/// moves to a pointer receiver is still reported on the method, as it is for a struct.
#[test]
fn a_receiver_change_on_a_defined_type_is_reported_beside_its_lost_interface() {
    let old = errcode_page("e <a href=\"#ErrCode\">ErrCode</a>", true);
    let new = errcode_page("e *<a href=\"#ErrCode\">ErrCode</a>", false);
    let findings = html_findings(&[&old], &[&new]);
    let reported = |rule: &str, symbol: &str| {
        findings
            .iter()
            .any(|f| f.rule == rule && f.symbol == format!("example.com/apidiff_recv.{symbol}"))
    };
    assert!(
        reported("TYPE_INTERFACE_REMOVED", "ErrCode"),
        "{findings:?}"
    );
    assert!(reported("API_CHANGED", "ErrCode.Error"), "{findings:?}");
}

/// A function of one `int` parameter and, when `variadic`, a trailing variadic one.
fn variadic_function(extra: &[(&str, &str)], variadic: Option<&str>) -> Snapshot {
    let mut params = vec![("a", "int")];
    params.extend_from_slice(extra);
    params.extend(variadic.map(|name| (name, "int")));
    let mut function = make_function("example.com/lib.Opt", &params, None);
    if variadic.is_some() {
        function.signature.as_mut().unwrap().params[params.len() - 1].kind = ParamKind::Variadic;
    }
    make_snapshot(vec![function])
}

/// A trailing variadic parameter keeps every call compiling, so it is for review, and it is not a
/// required parameter. A function value of the old type no longer fits.
#[test]
fn a_trailing_variadic_parameter_is_for_review_and_not_required() {
    let old = variadic_function(&[], None);
    let new = variadic_function(&[], Some("more"));
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
    let findings = run("PARAMETER_VARIADIC_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Review);
    assert_eq!(
        findings[0].message,
        "The function Opt has a new variadic parameter more. Calls written for the old signature still compile, but the function can no longer be assigned to a variable of its old function type."
    );
    assert_eq!(findings[0].facts.code, Code::ParameterVariadicAdded);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("more"));
}

/// A required parameter added next to the variadic one still breaks calls, and is reported alone.
#[test]
fn a_required_parameter_added_before_a_variadic_one_is_still_breaking() {
    let old = variadic_function(&[], None);
    let new = variadic_function(&[("b", "string")], Some("more"));
    let required = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(required.len(), 1);
    assert_eq!(required[0].severity, Severity::Breaking);
    assert_eq!(required[0].facts.parameter.as_deref(), Some("b, more"));
    assert!(run("PARAMETER_VARIADIC_ADDED", &old, &new).is_empty());
}

/// A function that already ended in a variadic parameter has nothing new to review.
#[test]
fn a_function_that_was_already_variadic_has_no_variadic_parameter_added() {
    let old = variadic_function(&[], Some("more"));
    assert!(run("PARAMETER_VARIADIC_ADDED", &old, &old).is_empty());
}

/// The page of `example.com/apidiff_variadic` with the declaration of `Opt`, a function or a method
/// of the interface `I`.
fn variadic_page(declaration: &str, interface: bool) -> String {
    let int = "<a href=\"/builtin#int\">int</a>";
    let declaration = declaration.replace("INT", int);
    match interface {
        false => package_page(
            "example.com/apidiff_variadic",
            &format!(
                r##"<h3 id="Opt" data-kind="function"><span>func Opt</span></h3>
<div class="Documentation-declaration"><pre>func Opt({declaration})</pre></div>"##
            ),
        ),
        true => package_page(
            "example.com/apidiff_variadic",
            &format!(
                r##"<h3 id="I" data-kind="type"><span>type I</span></h3>
<div class="Documentation-declaration"><pre>type I interface {{
<span id="I.Opt" data-kind="method">	Opt({declaration})
</span>}}</pre></div>"##
            ),
        ),
    }
}

/// Through every rule and the complete comparison, a variadic parameter added to a function is a
/// review finding and nothing breaking, while the same change on an interface method breaks every
/// implementation and stays breaking.
#[test]
fn a_trailing_variadic_parameter_breaks_nothing_unless_an_interface_must_take_it() {
    let (old, new) = ("a INT", "a INT, more ...INT");
    let function = html_findings(&[&variadic_page(old, false)], &[&variadic_page(new, false)]);
    assert!(
        function
            .iter()
            .any(|f| f.rule == "PARAMETER_VARIADIC_ADDED" && f.severity == Severity::Review),
        "{function:?}"
    );
    assert!(
        function.iter().all(|f| f.severity == Severity::Review),
        "{function:?}"
    );
    let method = html_findings(&[&variadic_page(old, true)], &[&variadic_page(new, true)]);
    assert!(
        method.iter().any(|f| f.severity == Severity::Breaking),
        "{method:?}"
    );
    assert!(
        method.iter().all(|f| f.rule != "PARAMETER_VARIADIC_ADDED"),
        "{method:?}"
    );
}
