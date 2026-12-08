use super::*;

#[test]
fn the_input_formats_are_html_and_json() {
    assert_eq!(InputFormat::parse("html").unwrap(), InputFormat::Html);
    assert_eq!(InputFormat::parse("json").unwrap(), InputFormat::Json);
    assert!(InputFormat::parse("xml").is_err());
}

#[test]
fn php_refuses_the_phpdocumentor_xml() {
    let xml = "<?xml version=\"1.0\"?><project name=\"Documentation\"></project>";
    assert!(adapt_with("php", InputFormat::Html, &[xml]).is_err());
}

#[test]
fn go_input_defaults_to_pkgsite_html() {
    let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<h3 id="F" data-kind="function">func F</h3><pre>func F() int</pre></body></html>"#;
    let s = adapt("go", page).unwrap();
    assert!(s.source.tool.contains("pkg.go.dev"), "{}", s.source.tool);
}

#[test]
fn dotnet_html_goes_through_the_docfx_html_adapter() {
    let page = r#"<html><body><article class="content wrap" data-uid="Lib.W">
<h1 id="w" data-uid="Lib.W" class="text-break">Class W</h1>
<h5 id="w_syntax">Syntax</h5><div class="codewrapper"><pre><code
class="lang-csharp hljs">public class W</code></pre></div>
</article></body></html>"#;
    let s = adapt("dotnet", page).unwrap();
    assert_eq!(s.source.format_version.as_deref(), Some("docfx-html"));
    assert_eq!(s.symbols[0].id, "Lib.W");
}

#[test]
fn json_input_is_rejected_for_every_language() {
    let json = r#"{"symbols": []}"#;
    for lang in LANGUAGES {
        assert!(adapt(lang, json).is_err(), "{lang}");
    }
    assert!(adapt("cobol", "{}").is_err());
}
