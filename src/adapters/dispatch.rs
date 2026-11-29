use super::format::InputFormat;
use super::{HTML_LANGUAGES, LANGUAGES, XML_LANGUAGES};
use crate::base::parser::LanguageParser;
use crate::dart;
use crate::dotnet;
use crate::go::parser::GoParser;
use crate::java;
use crate::languages::php::phpdoc;
use crate::languages::{php, rust};
use crate::model::Snapshot;
use crate::python;
use crate::ruby;
use crate::swift;
use crate::typescript;
use anyhow::{Result, bail};

pub fn adapt_with(language: &str, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
    if !LANGUAGES.contains(&language) {
        bail!("unknown language {language}; expected one of {LANGUAGES:?}");
    }
    match format {
        InputFormat::Html => adapt_html(language, inputs),
        InputFormat::Xml => adapt_xml(language, inputs),
        InputFormat::Json => adapt_json(language, inputs),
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
        "php" => phpdoc::adapt_html(inputs),
        other => bail!(
            "{other} has no HTML input; give its JSON dump (HTML is supported for {HTML_LANGUAGES:?})"
        ),
    }
}

fn adapt_xml(language: &str, inputs: &[&str]) -> Result<Snapshot> {
    match (language, inputs) {
        ("php", [one]) => phpdoc::adapt_xml(one),
        ("php", _) => bail!("php takes exactly one structure.xml, got {}", inputs.len()),
        (other, _) => bail!("{other} has no XML input; XML is supported for {XML_LANGUAGES:?}"),
    }
}

fn adapt_json(language: &str, inputs: &[&str]) -> Result<Snapshot> {
    match language {
        "swift" => match inputs {
            [one] => swift::parser::adapt(one),
            many => swift::parser::adapt_many(many),
        },
        "dotnet" => dotnet::parser::adapt_many(inputs),
        "go" => GoParser.parse(InputFormat::Json, inputs),
        _ => {
            let [input] = inputs else {
                bail!("{language} takes exactly one input, got {}", inputs.len());
            };
            match language {
                "java" => java::parser::adapt(input),
                "php" => php::adapt(input),
                "python" => python::parser::adapt(input),
                "ruby" => ruby::parser::adapt(input),
                "typescript" => typescript::parser::adapt(input),
                "rust" => rust::adapt(input),
                "dart" => dart::parser::adapt(input),
                other => bail!("unknown language {other}"),
            }
        }
    }
}
