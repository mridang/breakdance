use super::USAGE;
use super::rules::unknown_language;
use crate::ir::load::load;
use crate::ir::migrate;
use crate::ir::read;
use crate::ir::repo_files::RepoFiles;
use crate::ir::rule::{Severity, SnapshotPair};
use crate::ir::rules;
use crate::model::Snapshot;
use crate::reporters::{Report, Reporters, SourceRoot};
use anyhow::{Context, Result, bail};
use rusqlite::Connection;
use std::{fs, path::Path};

/// Reads one `<db>#<snapshot>` reference back into a snapshot. The database must exist.
pub(super) fn read_side(reference: &str) -> Result<Snapshot> {
    let (path, id) = reference
        .rsplit_once('#')
        .with_context(|| format!("{reference} is not <db>#<snapshot>"))?;
    let id: i64 = id
        .parse()
        .with_context(|| format!("snapshot id {id:?} in {reference} is not a number"))?;
    let conn = migrate::open_existing(Path::new(path))?;
    read::snapshot(&conn, id)
}

struct CheckArgs<'a> {
    positional: Vec<String>,
    language: Option<&'a String>,
    format: Option<&'a str>,
    repo_files: Option<&'a String>,
    base_files: Option<&'a String>,
    reporter_specs: Vec<String>,
}

impl<'a> CheckArgs<'a> {
    fn parse(args: &'a [String]) -> Result<Self> {
        let mut parsed = CheckArgs {
            positional: Vec::new(),
            language: None,
            format: None,
            repo_files: None,
            base_files: None,
            reporter_specs: Vec::new(),
        };
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match a.as_str() {
                "--language" => {
                    parsed.language = Some(it.next().context("--language needs a name")?);
                }
                "--format" => {
                    parsed.format =
                        Some(it.next().context("--format needs text or json")?.as_str());
                }
                "--reporter" => parsed
                    .reporter_specs
                    .push(it.next().context("--reporter needs a name")?.clone()),
                "--repo-files" => {
                    parsed.repo_files = Some(it.next().context("--repo-files needs a file")?);
                }
                "--repo-files-base" => {
                    parsed.base_files = Some(it.next().context("--repo-files-base needs a file")?);
                }
                "--source-root" => {
                    it.next().context("--source-root needs a directory")?;
                }
                flag if flag.starts_with("--") => bail!("unknown option {flag}\n{USAGE}"),
                _ => parsed.positional.push(a.clone()),
            }
        }
        Ok(parsed)
    }
}

pub(super) fn check(args: &[String]) -> Result<bool> {
    let CheckArgs {
        positional,
        language,
        format,
        repo_files,
        base_files,
        reporter_specs,
    } = CheckArgs::parse(args)?;
    let [old_ref, new_ref] = positional.as_slice() else {
        bail!("ir check needs <old.db>#<snapshot> <new.db>#<snapshot>\n{USAGE}");
    };
    let language =
        language.with_context(|| format!("ir check needs --language <lang>\n{USAGE}"))?;
    let reporters = Reporters::select(format, &reporter_specs)?;
    let rules = rules::for_language(language).with_context(|| unknown_language(language))?;

    let read_list = |path: &String| {
        let list = fs::read_to_string(path).with_context(|| format!("reading {path}"))?;
        anyhow::Ok(RepoFiles::parse(&list))
    };
    let repo_files = repo_files.map(read_list).transpose()?;
    let base_files = base_files.map(read_list).transpose()?;
    let root = SourceRoot::from_args(args);
    let mut old = read_side(old_ref)?;
    let mut new = read_side(new_ref)?;
    for (side, snapshot) in [(old_ref, &old), (new_ref, &new)] {
        if snapshot.language != language.as_str() {
            bail!(
                "{side} holds a {} snapshot, not {language}",
                snapshot.language
            );
        }
    }
    let root = match &repo_files {
        Some(files) => {
            old = base_files.as_ref().unwrap_or(files).resolve(old, &root);
            new = files.resolve(new, &root);
            SourceRoot::default()
        }
        None => root,
    };
    let mut scratch = Connection::open_in_memory()?;
    let pair = SnapshotPair {
        old: load(&mut scratch, &old)?,
        new: load(&mut scratch, &new)?,
    };
    let mut findings = Vec::new();
    for rule in &rules {
        findings.extend(rule.check(&scratch, pair)?);
    }
    let unexplained = rules::unexplained(language, &scratch, pair, &findings)?;
    findings.extend(unexplained);
    let findings = rules::distinct(language, findings);

    let breaking = findings.iter().any(|f| f.severity == Severity::Breaking);
    reporters.run(&Report::ir(findings).rooted(&root).annotatable())?;
    Ok(breaking)
}
