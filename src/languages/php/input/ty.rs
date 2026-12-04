//! A native type as the page shows it, with its nullable flag.

/// A native type as the page shows it, with its nullable flag.
pub(crate) struct Ty {
    pub(crate) text: String,
    pub(crate) nullable: bool,
}

impl Ty {
    /// The type of a rendered type text, with its nullable flag; `None` when the text is empty.
    /// A `?` prefix or a `null` member of a union makes the type nullable.
    pub(crate) fn from_text(text: &str) -> Option<Ty> {
        if text.is_empty() {
            return None;
        }
        let nullable =
            text.starts_with('?') || text.split('|').any(|p| p.eq_ignore_ascii_case("null"));
        Some(Ty {
            text: text.to_string(),
            nullable,
        })
    }
}

#[cfg(test)]
#[path = "ty.test.rs"]
mod tests;
