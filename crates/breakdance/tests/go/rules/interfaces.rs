//! Interface rule: a type that drops a method of a public interface stops implementing it.

use super::*;
use crate::common::html_findings;
use breakdance::ir::rule::Severity;

#[test]
fn a_type_that_drops_an_interface_method_is_flagged() {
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
    let concrete = |methods: &[&str]| {
        let mut out = vec![make_symbol(
            "example.com/lib.T",
            Kind::Struct,
            Some("example.com/lib"),
        )];
        for m in methods {
            out.push(make_symbol(
                &format!("example.com/lib.T.{m}"),
                Kind::Method,
                Some("example.com/lib.T"),
            ));
        }
        out
    };
    let mut old_symbols = interface(&["M"]);
    old_symbols.extend(concrete(&["M"]));
    let mut new_symbols = interface(&["M"]);
    new_symbols.extend(concrete(&[]));
    let findings = run(
        "TYPE_INTERFACE_REMOVED",
        &make_snapshot(old_symbols),
        &make_snapshot(new_symbols),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "example.com/lib.T");
    assert_eq!(
        findings[0].message,
        "The struct T no longer extends or implements example.com/lib.I. Code that uses it that way fails."
    );
}

/// A pkg.go.dev page for the package `p` at `path`, with the type blocks `body`.
pub fn package_page(path: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html><html><head><title>p package - {path} - Go Packages</title></head><body>
<h1 class="UnitHeader-titleHeading" data-test-id="UnitHeader-title">p</h1>
{body}
</body></html>"#
    )
}

/// The types of `example.com/apidiff_whole` as the page shows them on both sides: `WI1` with the
/// unexported method hidden, and `WS1` with its exported method. Neither side shows `m1`.
const WHOLE_BODY: &str = r##"<div class="Documentation-type">
<h4 tabindex="-1" id="WI1" data-kind="type" class="Documentation-typeHeader"><span>type WI1
<a class="Documentation-idLink" href="#WI1">¶</a></span></h4>
<div class="Documentation-declaration"><pre>type WI1 interface {
<span id="WI1.M1" data-kind="method">	M1()
</span>	<span class="comment">// contains filtered or unexported methods</span>
}</pre></div>
</div>
<div class="Documentation-type">
<h4 tabindex="-1" id="WS1" data-kind="type" class="Documentation-typeHeader"><span>type WS1
<a class="Documentation-idLink" href="#WS1">¶</a></span></h4>
<div class="Documentation-declaration"><pre>type WS1 <a href="/builtin#int">int</a></pre></div>
<div class="Documentation-typeMethod">
<h4 tabindex="-1" id="WS1.M1" data-kind="method" class="Documentation-typeMethodHeader">
<span>func (WS1) M1 <a class="Documentation-idLink" href="#WS1.M1">¶</a></span></h4>
<div class="Documentation-declaration"><pre>func (<a href="#WS1">WS1</a>) M1()</pre></div>
</div>
</div>"##;

/// Benchmark case `apidiff_whole`: `WI1` loses the unexported method `m1` and `WS1` loses its
/// `m1`. Both are unexported, so no page shows them and the two sides read the same.
#[test]
#[ignore = "IMPOSSIBLE_HTML: pkgsite never renders the unexported method m1"]
fn losing_an_unexported_interface_method_breaks_the_whole_package() {
    let page = package_page("example.com/apidiff_whole", WHOLE_BODY);
    let findings = html_findings(&[&page], &[&page]);
    assert!(
        findings.iter().any(|f| f.severity == Severity::Breaking),
        "{findings:?}"
    );
}

/// The interface `I3` of `example.com/apidiff_types` embeds `io.Reader` and declares `M()` on the
/// old side. The new side declares `Read` itself. The method set is the same, so the change is
/// compatible, but the page lists `Read` only on the new side.
#[test]
#[ignore = "OPEN: Read comes from the embedded io.Reader, whose methods the page does not render"]
fn an_interface_that_spells_out_an_embedded_method_is_not_breaking() {
    let old = package_page(
        "example.com/apidiff_types",
        r##"<div class="Documentation-type">
<h4 tabindex="-1" id="I3" data-kind="type" class="Documentation-typeHeader"><span>type I3
<a class="Documentation-idLink" href="#I3">¶</a></span></h4>
<div class="Documentation-declaration"><pre>type I3 interface {
	<a href="/io">io</a>.<a href="/io#Reader">Reader</a>
<span id="I3.M" data-kind="method">	M()
</span>}</pre></div>
</div>"##,
    );
    let new = package_page(
        "example.com/apidiff_types",
        r##"<div class="Documentation-type">
<h4 tabindex="-1" id="I3" data-kind="type" class="Documentation-typeHeader"><span>type I3
<a class="Documentation-idLink" href="#I3">¶</a></span></h4>
<div class="Documentation-declaration"><pre>type I3 interface {
<span id="I3.M" data-kind="method">	M()
</span><span id="I3.Read" data-kind="method">	Read([]<a href="/builtin#byte">byte</a>) (<a
href="/builtin#int">int</a>, <a href="/builtin#error">error</a>)
</span>}</pre></div>
</div>"##,
    );
    let findings = html_findings(&[&old], &[&new]);
    assert!(
        findings.iter().all(|f| f.severity != Severity::Breaking),
        "{findings:?}"
    );
}

/// The page of `example.com/apidiff_embed`: the interface `Namer` with `Name`, and `Sizer` with
/// `Weight`, which embeds `Namer` when `embeds` is set.
fn embed_page(embeds: bool) -> String {
    let embedded = if embeds {
        "\t<a href=\"#Namer\">Namer</a>\n"
    } else {
        ""
    };
    package_page(
        "example.com/apidiff_embed",
        &format!(
            r##"<div class="Documentation-type">
<h4 tabindex="-1" id="Namer" data-kind="type"><span>type Namer</span></h4>
<div class="Documentation-declaration"><pre>type Namer interface {{
<span id="Namer.Name" data-kind="method">	Name() <a href="/builtin#string">string</a>
</span>}}</pre></div>
</div>
<div class="Documentation-type">
<h4 tabindex="-1" id="Sizer" data-kind="type"><span>type Sizer</span></h4>
<div class="Documentation-declaration"><pre>type Sizer interface {{
{embedded}<span id="Sizer.Weight" data-kind="method">	Weight() <a href="/builtin#int">int</a>
</span>}}</pre></div>
</div>"##
        ),
    )
}

/// An interface that starts embedding another interface gains that interface's methods, which
/// every implementer must now have. It is breaking, and the method is named.
#[test]
fn an_interface_that_embeds_an_interface_gains_its_methods() {
    let findings = html_findings(&[&embed_page(false)], &[&embed_page(true)]);
    assert!(
        findings.iter().any(|f| f.rule == "INTERFACE_METHOD_ADDED"
            && f.severity == Severity::Breaking
            && f.message == "example.com/apidiff_embed.Sizer now requires the method Name. Every implementation must add it."),
        "{findings:?}"
    );
}

/// The page of `example.com/apidiff_embed2`: `Combined` embeds `Namer` and gains `Extra` when
/// `extra` is set, and `Plain` is a struct that never had a `Name` method.
fn combined_page(extra: bool) -> String {
    let extra = if extra {
        "<span id=\"Combined.Extra\" data-kind=\"method\">\tExtra()\n</span>"
    } else {
        ""
    };
    package_page(
        "example.com/apidiff_embed2",
        &format!(
            r##"<div class="Documentation-type">
<h4 tabindex="-1" id="Combined" data-kind="type"><span>type Combined</span></h4>
<div class="Documentation-declaration"><pre>type Combined interface {{
	<a href="#Namer">Namer</a>
{extra}}}</pre></div>
</div>
<div class="Documentation-type">
<h4 tabindex="-1" id="Namer" data-kind="type"><span>type Namer</span></h4>
<div class="Documentation-declaration"><pre>type Namer interface {{
<span id="Namer.Name" data-kind="method">	Name() <a href="/builtin#string">string</a>
</span>}}</pre></div>
</div>
<div class="Documentation-type">
<h4 tabindex="-1" id="Plain" data-kind="type"><span>type Plain</span></h4>
<div class="Documentation-declaration"><pre>type Plain struct{{}}</pre></div>
</div>"##
        ),
    )
}

/// A method added to an interface that embeds another is one finding. A struct that never had the
/// embedded interface's methods did not implement it, so it does not lose anything.
#[test]
fn a_method_added_to_an_embedding_interface_does_not_flood_unrelated_types() {
    let findings = html_findings(&[&combined_page(false)], &[&combined_page(true)]);
    let rules: Vec<_> = findings.iter().map(|f| f.rule).collect();
    assert_eq!(rules, ["INTERFACE_METHOD_ADDED"], "{findings:?}");
}

#[test]
fn a_type_that_drops_an_interface_reports_the_interface_as_its_old_parent() {
    let old = make_snapshot(vec![
        make_symbol(
            "example.com/lib.I",
            Kind::Interface,
            Some("example.com/lib"),
        ),
        make_symbol("example.com/lib.T", Kind::Struct, Some("example.com/lib")),
        make_symbol(
            "example.com/lib.T.M",
            Kind::Method,
            Some("example.com/lib.T"),
        ),
        make_symbol(
            "example.com/lib.I.M",
            Kind::Method,
            Some("example.com/lib.I"),
        ),
    ]);
    let new = make_snapshot(vec![
        make_symbol(
            "example.com/lib.I",
            Kind::Interface,
            Some("example.com/lib"),
        ),
        make_symbol(
            "example.com/lib.I.M",
            Kind::Method,
            Some("example.com/lib.I"),
        ),
        make_symbol("example.com/lib.T", Kind::Struct, Some("example.com/lib")),
    ]);
    let facts = &run("TYPE_INTERFACE_REMOVED", &old, &new)[0].facts;
    assert_eq!(facts.code, Code::ParentRemoved);
    assert_eq!(facts.kind, "struct");
    assert_eq!(facts.name, "T");
    assert_eq!(facts.before.as_deref(), Some("example.com/lib.I"));
}

#[test]
fn an_exported_method_added_to_an_interface_reports_the_method_as_the_member() {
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
    let facts = &run(
        "INTERFACE_METHOD_ADDED",
        &make_snapshot(interface(&["M"])),
        &make_snapshot(interface(&["M", "N"])),
    )[0]
    .facts;
    assert_eq!(facts.code, Code::MemberRequirementAdded);
    assert_eq!(facts.owner.as_deref(), Some("example.com/lib.I"));
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "N");
}
