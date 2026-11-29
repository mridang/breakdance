use super::*;

#[test]
fn html_for_a_json_only_language_errors() {
    for lang in LANGUAGES.iter().filter(|l| !HTML_LANGUAGES.contains(l)) {
        let e = adapt(lang, "<html><body></body></html>").unwrap_err();
        assert!(e.to_string().contains("has no HTML input"), "{lang}: {e}");
    }
}

#[test]
fn format_is_detected_by_extension_then_content() {
    let d = InputFormat::detect;
    assert_eq!(d(Some("a.HTML"), "{}"), InputFormat::Html);
    assert_eq!(d(Some("a.json"), "<x>"), InputFormat::Json);
    assert_eq!(d(None, "  <!DOCTYPE html>"), InputFormat::Html);
    assert_eq!(d(Some("dump"), "{\"a\":1}"), InputFormat::Json);
    assert_eq!(
        d(None, "<?xml version=\"1.0\"?><project/>"),
        InputFormat::Xml
    );
    assert_eq!(d(Some("structure.xml"), "<project/>"), InputFormat::Xml);
    assert_eq!(InputFormat::parse("xml").unwrap(), InputFormat::Xml);
    assert!(InputFormat::parse("yaml").is_err());
}

#[test]
fn php_default_input_is_the_phpdocumentor_xml() {
    let xml = "<?xml version=\"1.0\"?><project name=\"Documentation\"></project>";
    let s = adapt_with("php", InputFormat::Xml, &[xml]).unwrap();
    assert_eq!(s.source.tool, "phpDocumentor");
    assert!(s.symbols.is_empty());
    assert!(adapt_with("php", InputFormat::Xml, &[xml, xml]).is_err());
    let e = adapt_with("java", InputFormat::Xml, &[xml]).unwrap_err();
    assert!(e.to_string().contains("has no XML input"), "{e}");
}

#[test]
fn go_input_defaults_to_pkgsite_html() {
    let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<h3 id="F" data-kind="function">func F</h3><pre>func F() int</pre></body></html>"#;
    assert_eq!(InputFormat::detect(None, page), InputFormat::Html);
    let s = adapt("go", page).unwrap();
    assert!(s.source.tool.contains("pkg.go.dev"), "{}", s.source.tool);
}

#[test]
fn dotnet_html_goes_through_the_docfx_html_adapter() {
    let page = r#"<html><body><article class="content wrap" data-uid="Lib.W">
<h1 id="w" data-uid="Lib.W" class="text-break">Class W</h1>
<h5 id="w_syntax">Syntax</h5><div class="codewrapper"><pre><code class="lang-csharp hljs">public class W</code></pre></div>
</article></body></html>"#;
    assert_eq!(
        InputFormat::detect(Some("Lib.W.html"), page),
        InputFormat::Html
    );
    let s = adapt("dotnet", page).unwrap();
    assert_eq!(s.source.format_version.as_deref(), Some("docfx-html"));
    assert_eq!(s.symbols[0].id, "Lib.W");
}

#[test]
fn json_still_goes_through_the_json_adapter() {
    let s = adapt(
        "go",
        include_str!("../../tests/fixtures/go/samples/leakdemo.json"),
    )
    .unwrap();
    assert!(s.source.tool.contains("extractors/go"));
    assert!(adapt("go", "{}").is_err());
    assert!(adapt("cobol", "{}").is_err());
}
