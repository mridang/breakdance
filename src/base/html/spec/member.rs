//! One member of a page: the kind its section gives it and the values its record read.

use super::values::Values;

/// A member read from a section of a page.
pub struct Member {
    /// The kind the member's section gives it.
    pub kind: &'static str,
    /// The values the section's record read from the member's element.
    pub values: Values,
}

impl Member {
    /// A member of the given kind with the given values.
    pub fn new(kind: &'static str, values: Values) -> Self {
        Self { kind, values }
    }
}

#[cfg(test)]
#[path = "member.test.rs"]
mod tests;
