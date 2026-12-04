//! What reading a page yields: the type's own values and its members in document order.

use super::member::Member;
use super::values::Values;

/// The values read from one type page.
pub struct PageValues {
    /// The values of the type the page documents.
    pub own: Values,
    /// Every member of the page, in document order, each with its section's kind.
    pub members: Vec<Member>,
}

impl PageValues {
    /// The members of one kind, in document order.
    pub fn of_kind(&self, kind: &str) -> Vec<&Member> {
        self.members
            .iter()
            .filter(|member| member.kind == kind)
            .collect()
    }
}

#[cfg(test)]
#[path = "page_values.test.rs"]
mod tests;
