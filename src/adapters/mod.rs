use crate::languages::php::phpdoc;
use crate::languages::{dart, dotnet, go, java, php, python, ruby, rust, swift, typescript};
use crate::model::Snapshot;
use anyhow::{Result, bail};

pub const LANGUAGES: &[&str] = &[
    "java",
    "dotnet",
    "php",
    "python",
    "ruby",
    "typescript",
    "go",
    "rust",
    "swift",
    "dart",
];

/// Languages whose documentation can also be read from HTML; every other language is JSON only.
pub const HTML_LANGUAGES: &[&str] = &[
    "go",
    "dart",
    "python",
    "typescript",
    "rust",
    "swift",
    "java",
    "ruby",
    "dotnet",
    "php",
];

/// Languages whose tool writes XML documentation that is read directly (phpDocumentor's
/// `structure.xml` for PHP).
pub const XML_LANGUAGES: &[&str] = &["php"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFormat {
    Json,
    Html,
    Xml,
}

impl InputFormat {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "json" => Ok(Self::Json),
            "html" => Ok(Self::Html),
            "xml" => Ok(Self::Xml),
            other => bail!("unknown input format {other}; expected json, html or xml"),
        }
    }

    /// By file extension (`.html`, `.htm`, `.json`, `.xml`) when the name has one, else by content:
    /// an XML declaration means XML, any other `<` means HTML, and everything else is JSON.
    pub fn detect(name: Option<&str>, text: &str) -> Self {
        let ext = name
            .and_then(|n| n.rsplit_once('.'))
            .map(|(_, e)| e.to_ascii_lowercase());
        let head = text.trim_start();
        match ext.as_deref() {
            Some("html" | "htm") => Self::Html,
            Some("json") => Self::Json,
            Some("xml") => Self::Xml,
            _ if head.starts_with("<?xml") => Self::Xml,
            _ if head.starts_with('<') => Self::Html,
            _ => Self::Json,
        }
    }
}

/// One input, format picked by content (the CLI picks by file name first, see `main`).
#[cfg(test)]
pub fn adapt(language: &str, input: &str) -> Result<Snapshot> {
    adapt_with(language, InputFormat::detect(None, input), &[input])
}

/// Convert `inputs` (all in `format`) for `language`. JSON takes one input, except swift, which
/// merges several symbol graphs; HTML takes one page per package (go), per documented
/// declaration (dart) or per module (python, mkdocstrings-python pages).
/// declaration (dart), or per class or module (ruby, from `yard doc`).
/// declaration (dart) or per type (dotnet).
pub fn adapt_with(language: &str, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
    if !LANGUAGES.contains(&language) {
        bail!("unknown language {language}; expected one of {LANGUAGES:?}");
    }
    match format {
        InputFormat::Html => match language {
            "go" => go::adapt_html(inputs),
            "dart" => dart::adapt_html(inputs),
            "python" => python::adapt_html(inputs),
            "typescript" => typescript::adapt_html(inputs),
            "rust" => rust::adapt_html(inputs),
            "swift" => swift::adapt_html(inputs),
            "java" => java::adapt_html(inputs),
            "ruby" => ruby::adapt_html(inputs),
            "dotnet" => dotnet::adapt_html(inputs),
            "php" => phpdoc::adapt_html(inputs),
            other => bail!(
                "{other} has no HTML input; give its JSON dump (HTML is supported for {HTML_LANGUAGES:?})"
            ),
        },
        InputFormat::Xml => match (language, inputs) {
            ("php", [one]) => phpdoc::adapt_xml(one),
            ("php", _) => bail!("php takes exactly one structure.xml, got {}", inputs.len()),
            (other, _) => bail!("{other} has no XML input; XML is supported for {XML_LANGUAGES:?}"),
        },
        InputFormat::Json => {
            if language == "swift" {
                return match inputs {
                    [one] => swift::adapt(one),
                    many => swift::adapt_many(many),
                };
            }
            if language == "dotnet" {
                return dotnet::adapt_many(inputs);
            }
            let [input] = inputs else {
                bail!("{language} takes exactly one input, got {}", inputs.len());
            };
            match language {
                "java" => java::adapt(input),
                "php" => php::adapt(input),
                "python" => python::adapt(input),
                "ruby" => ruby::adapt(input),
                "typescript" => typescript::adapt(input),
                "go" => go::adapt(input),
                "rust" => rust::adapt(input),
                "dart" => dart::adapt(input),
                other => bail!("unknown language {other}"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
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
            include_str!("../../languages/go/fixtures/samples/leakdemo.json"),
        )
        .unwrap();
        assert!(s.source.tool.contains("extractors/go"));
        assert!(adapt("go", "{}").is_err());
        assert!(adapt("cobol", "{}").is_err());
    }
}
