//! The docstring a page's description becomes: each line of the text, prefixed as a `///` comment.

/// The lines of a description, to be written as `///` comments.
pub(crate) struct DocLines<'a>(&'a str);

impl<'a> DocLines<'a> {
    /// The description text.
    pub(crate) fn new(text: &'a str) -> Self {
        Self(text)
    }

    /// Each line prefixed with `/// `, with trailing spaces dropped, joined by newlines.
    pub(crate) fn render(&self) -> String {
        self.0
            .lines()
            .map(|l| format!("/// {l}").trim_end().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
#[path = "doc_lines.test.rs"]
mod tests;
