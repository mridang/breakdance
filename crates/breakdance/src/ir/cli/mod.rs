//! `breakdance ir`: import snapshots into IR databases, check two snapshots with the rules of their
//! language, and list those rules. `run` returns true when a breaking finding was reported (exit
//! 1); usage and I/O errors are `Err` (exit 2). Both sides of a check are read back from their
//! databases and loaded into one scratch database, so the rules always see one pair.

mod check;
mod import;
pub(crate) mod output;
mod rules;

#[cfg(test)]
mod tests;

use anyhow::{Result, bail};
use check::check;
use import::import;
use rules::rules_command;

const USAGE: &str = "usage:
  breakdance ir import <language> <input>... [--format html] --db <file.db>
    (reads the inputs as `import` does, or a single snapshot JSON as `import -o` writes it, and
     writes the snapshot into the IR tables of <file.db>; prints the snapshot id)
  breakdance ir check <old.db>#<snapshot> <new.db>#<snapshot> --language <language> \
  [--reporter <name>[:<path>]]... [--source-root <dir>] [--repo-files <list>] [--repo-files-base <list>]
    (runs every rule registered for the language and reports the findings with the
     selected reporters; names: console, sarif, github, json; exit 1 when a finding is breaking;
     --repo-files names a text file with one repository file path per line, and each reported
     file is then the one listed file the documentation points at, or none; --repo-files-base lists the files of the old snapshot's revision, which
     a symbol that was removed is placed in, and defaults to --repo-files)
  breakdance ir rules --language <language>
    (lists the rules registered for the language)";

/// Runs one `ir` subcommand. True when `check` found a breaking change.
pub fn run(args: &[String]) -> Result<bool> {
    match args.first().map(String::as_str) {
        Some("import") => import(&args[1..]).map(|()| false),
        Some("check") => check(&args[1..]),
        Some("rules") => rules_command(&args[1..]).map(|()| false),
        _ => bail!("{USAGE}"),
    }
}
