//! One named value a page or a member reads: a selector, how the matched element is read, and the
//! elements its text skips.

use super::read::Read;
use super::value::Value;
use crate::base::html::{Links, Node};

/// A field of a record. It selects one element, or every match when `many` is set, under the
/// element the record reads, and reads each matched element with its `Read`.
pub struct Field {
    /// The name the value is stored under.
    name: &'static str,
    /// The CSS selector of the element to read, or none to read the scope element itself.
    select: Option<&'static str>,
    /// How the matched element is read.
    read: Read,
    /// Selectors of elements dropped, with their text, from the text the field reads.
    skip: &'static [&'static str],
    /// Whether every match is read, giving a list, rather than only the first.
    many: bool,
}

impl Field {
    /// A field that reads the first element matching `select` under the scope element.
    pub const fn within(name: &'static str, select: &'static str, read: Read) -> Self {
        Self {
            name,
            select: Some(select),
            read,
            skip: &[],
            many: false,
        }
    }

    /// A field that reads the scope element itself.
    pub const fn itself(name: &'static str, read: Read) -> Self {
        Self {
            name,
            select: None,
            read,
            skip: &[],
            many: false,
        }
    }

    /// The same field, dropping the elements `skip` names from the text it reads.
    pub const fn skipping(self, skip: &'static [&'static str]) -> Self {
        Self { skip, ..self }
    }

    /// The same field, reading every match into a list rather than only the first.
    pub const fn many(self) -> Self {
        Self { many: true, ..self }
    }

    /// The name the value is stored under.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The value this field reads from the scope element, or none when nothing it reads has a
    /// value. Existence fields always have one.
    pub fn value(&self, scope: Node<'_>, links: Option<&dyn Links>) -> Option<Value> {
        if matches!(self.read, Read::Exists) {
            return Some(Value::Flag(!self.targets(scope).is_empty()));
        }
        if self.many {
            let texts = self
                .targets(scope)
                .into_iter()
                .filter_map(|node| self.read.of(node, self.skip, links))
                .collect();
            return Some(Value::List(texts));
        }
        self.target(scope)
            .and_then(|node| self.read.of(node, self.skip, links))
            .map(Value::Text)
    }

    /// Every element the field selects under the scope, in document order.
    fn targets<'a>(&self, scope: Node<'a>) -> Vec<Node<'a>> {
        match self.select {
            None => vec![scope],
            Some(css) => scope.all(css),
        }
    }

    /// The first element the field selects under the scope.
    fn target<'a>(&self, scope: Node<'a>) -> Option<Node<'a>> {
        match self.select {
            None => Some(scope),
            Some(css) => scope.first(css),
        }
    }
}

#[cfg(test)]
#[path = "field.test.rs"]
mod tests;
