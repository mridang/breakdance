use super::USAGE;
use crate::ir::rules;
use anyhow::{Context, Result, bail};

pub(super) fn rules_command(args: &[String]) -> Result<()> {
    let mut language: Option<&String> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--language" => language = Some(it.next().context("--language needs a name")?),
            other => bail!("unknown argument {other}\n{USAGE}"),
        }
    }
    let language =
        language.with_context(|| format!("ir rules needs --language <lang>\n{USAGE}"))?;
    let rules = rules::for_language(language).with_context(|| unknown_language(language))?;
    for rule in &rules {
        println!(
            "{}\t{}\t{}",
            rule.id(),
            rule.severity().as_str(),
            rule.message()
        );
    }
    let (id, severity, message) = rules::unexplained_spec();
    println!("{id}\t{severity}\t{message}");
    Ok(())
}

pub(super) fn unknown_language(language: &str) -> String {
    let known: Vec<&str> = rules::languages().collect();
    format!("unknown language {language}; expected one of {known:?}")
}
