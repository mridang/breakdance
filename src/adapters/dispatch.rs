use super::format::InputFormat;
use super::{HTML_LANGUAGES, LANGUAGES, XML_LANGUAGES};
use crate::base::parser::LanguageParser;
use crate::languages::dart;
use crate::languages::dotnet;
use crate::languages::go::parser::GoParser;
use crate::languages::java;
use crate::languages::php;
use crate::languages::python;
use crate::languages::ruby;
use crate::languages::rust;
use crate::languages::swift;
use crate::languages::typescript;
use crate::model::Snapshot;
use anyhow::{Result, bail};

pub fn adapt_with(language: &str, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
    if !LANGUAGES.contains(&language) {
        bail!("unknown language {language}; expected one of {LANGUAGES:?}");
    }
    match format {
        InputFormat::Html => adapt_html(language, inputs),
        InputFormat::Xml => adapt_xml(language, inputs),
    }
}

fn adapt_html(language: &str, inputs: &[&str]) -> Result<Snapshot> {
    match language {
        "go" => GoParser.parse(InputFormat::Html, inputs),
        "dart" => dart::parser::adapt_html(inputs),
        "python" => python::parser::adapt_html(inputs),
        "typescript" => typescript::parser::adapt_html(inputs),
        "rust" => rust::adapt_html(inputs),
        "swift" => swift::parser::adapt_html(inputs),
        "java" => java::parser::adapt_html(inputs),
        "ruby" => ruby::parser::adapt_html(inputs),
        "dotnet" => dotnet::parser::adapt_html(inputs),
        "php" => php::parser::adapt_html(inputs),
        other => bail!(
            "{other} has no HTML input; HTML is supported for \
            {HTML_LANGUAGES:?})"
        ),
    }
}

fn adapt_xml(language: &str, inputs: &[&str]) -> Result<Snapshot> {
    match (language, inputs) {
        ("php", [one]) => php::parser::adapt_xml(one),
        ("php", _) => bail!("php takes exactly one structure.xml, got {}", inputs.len()),
        (other, _) => bail!("{other} has no XML input; XML is supported for {XML_LANGUAGES:?}"),
    }
}
