//! One member of a page: the kind its section gives it, the values its record read, and the members
//! nested under it.

use super::values::Values;

/// A member read from a section of a page. Its children are the members its section nested under
/// it, each with its own children, so a module's members hold its classes and a class holds its
/// methods.
#[derive(Debug, Clone, PartialEq)]
pub struct Member {
    /// The kind the member's section gives it.
    pub kind: &'static str,
    /// The values the section's record read from the member's element.
    pub values: Values,
    /// The members nested under this one, in document order. Empty for a flat section.
    pub children: Vec<Member>,
}

impl Member {
    /// A member of the given kind with the given values and no nested members.
    pub fn new(kind: &'static str, values: Values) -> Self {
        Self {
            kind,
            values,
            children: vec![],
        }
    }

    /// The same member with the given nested members.
    pub fn with_children(self, children: Vec<Member>) -> Self {
        Self { children, ..self }
    }

    /// The nested members of one kind, in document order.
    pub fn children_of(&self, kind: &str) -> Vec<&Member> {
        self.children
            .iter()
            .filter(|child| child.kind == kind)
            .collect()
    }
}

#[cfg(test)]
#[path = "member.test.rs"]
mod tests;
