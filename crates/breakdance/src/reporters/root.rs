//! The `--source-root` prefix: joins it to every reported path, so a path relative to a package
//! matches the repository root, as GitHub annotations and SARIF need.

#[cfg(test)]
#[path = "root.test.rs"]
mod tests;

/// The directory that every reported path is relative to, or none to report paths as they are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceRoot {
    dir: Option<String>,
}

impl SourceRoot {
    /// A root at `dir`, or no root when `dir` is none.
    pub fn new(dir: Option<&str>) -> Self {
        Self {
            dir: dir.map(str::to_string),
        }
    }

    /// The root a command line names with `--source-root <dir>`; the last one wins, and with
    /// none there is no root.
    pub fn from_args(args: &[String]) -> Self {
        let dir = args
            .windows(2)
            .filter(|pair| pair[0] == "--source-root")
            .map(|pair| pair[1].as_str())
            .next_back();
        SourceRoot::new(dir)
    }

    /// The path with the root in front, `/`-separated and without `.` or empty segments. With no
    /// root the path is returned unchanged. A path that already starts with the root, as one
    /// read from a source link does, does not get it twice.
    pub fn join(&self, path: &str) -> String {
        match &self.dir {
            None => path.to_string(),
            Some(dir) => {
                let (dir, path) = (SourceRoot::normalise(dir), SourceRoot::normalise(path));
                if path.starts_with(&format!("{dir}/")) {
                    path
                } else {
                    SourceRoot::normalise(&format!("{dir}/{path}"))
                }
            }
        }
    }

    /// The optional path with the root in front, as `join` gives it.
    pub fn join_opt(&self, path: Option<String>) -> Option<String> {
        path.map(|path| self.join(&path))
    }

    /// The path with `\` turned into `/` and its `.` and empty segments dropped. A leading `/`
    /// is kept, and a path left with no segments is `.`.
    fn normalise(path: &str) -> String {
        let unified = path.replace('\\', "/");
        let segments: Vec<&str> = unified
            .split('/')
            .filter(|segment| !segment.is_empty() && *segment != ".")
            .collect();
        let joined = segments.join("/");
        match (unified.starts_with('/'), joined.is_empty()) {
            (true, _) => format!("/{joined}"),
            (false, true) => ".".to_string(),
            (false, false) => joined,
        }
    }
}
