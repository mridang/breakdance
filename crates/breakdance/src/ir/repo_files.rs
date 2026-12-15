//! The repository's file names, given with `--repo-files`, and the match of each location the
//! documentation states against them. Only names are compared; no file is read.

#[cfg(test)]
#[path = "repo_files.test.rs"]
mod tests;

use crate::model::{Kind, Location, Snapshot, Symbol};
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

    /// Whether the repository has a file at exactly this path.
    pub fn contains(&self, path: &str) -> bool {
        self.files.iter().any(|file| file == path)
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
                let stated = symbol.location.clone();
                let location = match &stated {
                    Some(location) => {
                        let file = self
                            .matching(location, &language, &name, root)
                            .map(str::to_string);
                        file.map(|file| Location {
                            file,
                            ..location.clone()
                        })
                    }
                    None => self.only_go_file(&language, &package, &symbol, root),
                };
                Symbol { location, ..symbol }
            })
            .collect();
        Snapshot {
            symbols,
            ..snapshot
        }
    }

    /// The only Go file of the package folder, for a constant or variable that pkgsite links no
    /// source for. None when the folder holds none, or more than one, non-test `.go` file.
    fn only_go_file(
        &self,
        language: &str,
        module: &str,
        symbol: &Symbol,
        root: &SourceRoot,
    ) -> Option<Location> {
        if language != "go" || !matches!(symbol.kind, Kind::Constant | Kind::Variable) {
            return None;
        }
        let path = symbol.parent.as_deref()?;
        let folder = match path.strip_prefix(module)? {
            "" => "",
            rest => rest.strip_prefix('/')?,
        };
        let folder = root.join(folder);
        let found: Vec<&str> = self
            .files
            .iter()
            .filter(|file| file.ends_with(".go") && !file.ends_with("_test.go"))
            .filter(|file| {
                let dir = file.rsplit_once('/').map_or("", |(dir, _)| dir);
                dir == folder || (!folder.is_empty() && dir.ends_with(&format!("/{folder}")))
            })
            .map(String::as_str)
            .collect();
        match found.as_slice() {
            [file] => Some(Location {
                file: (*file).to_string(),
                line: None,
                linked: true,
            }),
            _ => None,
        }
    }

    /// The listed file a source link names. The link's path starts after the first segment of its
    /// ref, so a ref with slashes, such as a branch `fix/x`, leaves its other segments in front of
    /// the path. Up to `LINKED_REF_SEGMENTS` of them are dropped, the longest path that is listed
    /// winning.
    fn linked(&self, stated: &str) -> Option<&str> {
        let mut rest = stated;
        for _ in 0..=Self::LINKED_REF_SEGMENTS {
            if let Some(file) = self.files.iter().find(|f| *f == rest) {
                return Some(file);
            }
            rest = rest.split_once('/')?.1;
        }
        None
    }

    /// The most segments of a ref that a source link's path can start with after its first.
    const LINKED_REF_SEGMENTS: usize = 3;

    /// The one listed file the location names. A path from a source link must be listed as it
    /// stands. Any other path must be the end of exactly one file, or of exactly one file in a
    /// folder named after `package`. A Python path that no file ends with is read once more without
    /// its first folder.
    fn matching(
        &self,
        location: &Location,
        language: &str,
        package: &str,
        root: &SourceRoot,
    ) -> Option<&str> {
        let stated = location.file.replace('\\', "/");
        let stated = stated.trim_start_matches("./");
        if location.linked {
            return self.linked(stated);
        }
        let found = self.ending(&root.join(stated));
        match found.as_slice() {
            [(file, _)] => Some(file),
            [] if language == "python" => self.without_checkout_folder(stated, root),
            _ => in_package(&found, package),
        }
    }

    /// The listed files that a path is, or the end of, each with the folders in front of it.
    fn ending(&self, path: &str) -> Vec<(&str, &str)> {
        let suffix = format!("/{path}");
        self.files
            .iter()
            .filter_map(|file| {
                let folders = match file.strip_suffix(&suffix) {
                    Some(folders) => folders,
                    None => (file == path).then_some("")?,
                };
                Some((file.as_str(), folders))
            })
            .collect()
    }

    /// The listed file at the repository root that a path names once its first folder is dropped,
    /// for a path that starts with the name of the checkout folder, as `my-aws/compute.py` does
    /// for `compute.py`. Only a path that no file ends with is read this way.
    fn without_checkout_folder(&self, stated: &str, root: &SourceRoot) -> Option<&str> {
        let (_, rest) = stated.split_once('/')?;
        let path = root.join(rest);
        self.files
            .iter()
            .map(String::as_str)
            .find(|file| *file == path)
    }
}

/// The name whose folder holds the symbol's files: the root of the symbol's id where that names
/// the crate or module, and the snapshot's package elsewhere.
fn owner(language: &str, package: &str, symbol: &Symbol) -> String {
    match language {
        "rust" | "python" => {
            let declared = symbol.ext.get("location_crate").and_then(|v| v.as_str());
            let root = symbol.id.split([':', '.']).next().unwrap_or("");
            folded(declared.unwrap_or(root))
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
