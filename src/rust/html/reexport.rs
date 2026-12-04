//! One re-export listed on a module page: `pub use path::Item as Alias;` (globs are not listed).

/// A re-export as written: the source path and the alias it is given, if any.
pub(crate) struct Reexport {
    pub(crate) src: String,
    pub(crate) alias: Option<String>,
}

impl Reexport {
    /// Reads the text of a re-export entry; none for a glob (`*`).
    pub(crate) fn parse(spec: &str) -> Option<Self> {
        let spec = spec
            .trim_start_matches("pub ")
            .trim_start_matches("use ")
            .trim_end_matches(';')
            .trim();
        if spec.ends_with('*') {
            return None;
        }
        let (src, alias) = match spec.split_once(" as ") {
            Some((s, a)) => (s.trim().to_string(), Some(a.trim().to_string())),
            None => (spec.to_string(), None),
        };
        Some(Self { src, alias })
    }

    /// The name the module exports the item under: the alias, else the source's last segment.
    pub(crate) fn export_name(&self) -> String {
        match &self.alias {
            Some(a) => a.clone(),
            None => self
                .src
                .rsplit("::")
                .next()
                .unwrap_or(&self.src)
                .to_string(),
        }
    }
}
