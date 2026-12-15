//! The repository's file names, given with `--repo-files`, and the match of each location the
//! documentation states against them. Only names are compared; no file is read.

#[cfg(test)]
#[path = "repo_files.test.rs"]
mod tests;

use crate::model::{Location, Snapshot, Symbol};
use crate::reporters::SourceRoot;

/// Every file of the repository, each by its path from the repository root.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepoFiles {
    files: Vec<String>,
}

impl RepoFiles {
    /// The files listed one per line. Empty lines and a leading `./` are dropped.
    pub fn parse(list: &str) -> Self {
        let files = list
            .lines()
            .map(|line| line.trim_start_matches("./"))
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        Self { files }
    }

    /// The snapshot with every location renamed to a listed file, and every location that
    /// matches no file, or more than one, removed. `root` is put in front of a path that no
    /// source link gave before it is matched.
    pub fn resolve(&self, snapshot: Snapshot, root: &SourceRoot) -> Snapshot {
        let package = snapshot.package.clone();
        let language = snapshot.language.clone();
        let symbols = snapshot
            .symbols
            .into_iter()
            .map(|symbol| {
                let name = owner(&language, &package, &symbol);
                let stated = symbol
                    .location
                    .clone()
                    .or_else(|| library_file(&language, &symbol.id));
                let location = stated.as_ref().and_then(|location| {
                    let file = self.matching(location, &name, root)?.to_string();
                    Some(Location {
                        file,
                        ..location.clone()
                    })
                });
                Symbol { location, ..symbol }
            })
            .collect();
        Snapshot {
            symbols,
            ..snapshot
        }
    }

    /// The one listed file the location names. A path from a source link must be listed as it
    /// stands. Any other path must be the end of exactly one file, or of exactly one file in a
    /// folder named after `package`.
    fn matching(&self, location: &Location, package: &str, root: &SourceRoot) -> Option<&str> {
        let stated = location.file.replace('\\', "/");
        let stated = stated.trim_start_matches("./");
        if location.linked {
            return self.files.iter().find(|f| *f == stated).map(String::as_str);
        }
        let path = root.join(stated);
        let suffix = format!("/{path}");
        let found: Vec<(&str, &str)> = self
            .files
            .iter()
            .filter_map(|file| {
                let folders = match file.strip_suffix(&suffix) {
                    Some(folders) => folders,
                    None => (*file == path).then_some("")?,
                };
                Some((file.as_str(), folders))
            })
            .collect();
        match found.as_slice() {
            [(file, _)] => Some(file),
            _ => in_package(&found, package),
        }
    }
}

/// The file of the library that a Dart id such as `package:pkg/src_a.dart#f` names, which the
/// package URI places under `lib/`, for a symbol whose page links no source.
fn library_file(language: &str, id: &str) -> Option<Location> {
    let (library, _) = id.strip_prefix("package:")?.split_once('#')?;
    let (_, path) = library.split_once('/')?;
    (language == "dart").then(|| Location {
        file: format!("lib/{path}"),
        line: None,
        linked: false,
    })
}

/// The name whose folder holds the symbol's files: the root of the symbol's id where that names
/// the crate or module, and the snapshot's package elsewhere.
fn owner(language: &str, package: &str, symbol: &Symbol) -> String {
    match language {
        "rust" | "python" => {
            let root = symbol.id.split([':', '.']).next().unwrap_or("");
            folded(root)
        }
        _ => {
            let mut segments = package.rsplit(['/', '\\']);
            let last = segments.next().unwrap_or("");
            match is_major_version(last) {
                true => folded(segments.next().unwrap_or("")),
                false => folded(last),
            }
        }
    }
}

/// The one file below a folder that carries the whole name, else the one below a folder that
/// carries its last words, as `mago` does for `dprint_plugin_mago`.
fn in_package<'a>(found: &[(&'a str, &str)], name: &str) -> Option<&'a str> {
    let only = |matches: &dyn Fn(&str) -> bool| -> Option<Vec<&'a str>> {
        let kept: Vec<&str> = found
            .iter()
            .filter(|(_, folders)| folders.split('/').any(|f| matches(&folded(f))))
            .map(|(file, _)| *file)
            .collect();
        (!kept.is_empty()).then_some(kept)
    };
    let whole = only(&|folder| !folder.is_empty() && folder == name);
    let kept = whole
        .or_else(|| only(&|folder| !folder.is_empty() && name.ends_with(&format!("_{folder}"))))?;
    match kept.as_slice() {
        [file] => Some(file),
        _ => None,
    }
}

/// A name as folders and packages are compared: lower case, with `-` and `.` as `_`.
fn folded(name: &str) -> String {
    name.to_lowercase().replace(['-', '.'], "_")
}

/// Whether the segment is a Go major version suffix, such as `v2`.
fn is_major_version(segment: &str) -> bool {
    segment
        .strip_prefix('v')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}
