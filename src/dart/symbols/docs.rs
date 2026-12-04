//! The docstring of a symbol: the `///` comment lines the page wrote, without their markers.

/// A docstring as the page wrote it.
pub(super) struct Docs<'a>(&'a str);

impl<'a> Docs<'a> {
    /// The raw docstring.
    pub(super) fn new(raw: &'a str) -> Self {
        Self(raw)
    }

    /// The docstring without its comment markers, or `None` when nothing is left of it.
    pub(super) fn strip(&self) -> Option<String> {
        let lines: Vec<String> = self
            .0
            .lines()
            .map(|l| {
                let l = l.trim_start();
                if let Some(r) = l.strip_prefix("///") {
                    r.strip_prefix(' ').unwrap_or(r).to_string()
                } else {
                    l.trim_start_matches("/**")
                        .trim_end_matches("*/")
                        .trim_start_matches('*')
                        .trim()
                        .to_string()
                }
            })
            .collect();
        let t = lines.join("\n").trim().to_string();
        if t.is_empty() { None } else { Some(t) }
    }
}
