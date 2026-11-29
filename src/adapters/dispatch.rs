use super::format::InputFormat;
use super::{HTML_LANGUAGES, LANGUAGES, XML_LANGUAGES};
use crate::base::parser::LanguageParser;
use crate::go::parser::GoParser;
use crate::languages::php::phpdoc;
use crate::languages::{dart, dotnet, java, php, python, ruby, rust, swift, typescript};
use crate::model::Snapshot;
use anyhow::{Result, bail};

pub fn adapt_with(language: &str, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
    if !LANGUAGES.contains(&language) {
        bail!("unknown language {language}; expected one of {LANGUAGES:?}");
    }
    match format {
        InputFormat::Html => match language {
            "go" => GoParser.parse(InputFormat::Html, inputs),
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
                "go" => GoParser.parse(InputFormat::Json, inputs),
                "rust" => rust::adapt(input),
                "dart" => dart::adapt(input),
                other => bail!("unknown language {other}"),
            }
        }
    }
}
