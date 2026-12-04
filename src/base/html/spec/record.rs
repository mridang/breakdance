//! A named set of fields read from one element into its values.

use super::field::Field;
use super::values::Values;
use crate::base::html::{Links, Node};

/// The fields read from one element. Fields with no value are left out of the result.
pub struct Record {
    /// The fields, in the order the spec lists them.
    fields: &'static [Field],
}

impl Record {
    /// A record of the given fields.
    pub const fn new(fields: &'static [Field]) -> Self {
        Self { fields }
    }

    /// The values of every field of the record, read from the scope element.
    pub fn read(&self, scope: Node<'_>, links: Option<&dyn Links>) -> Values {
        self.fields
            .iter()
            .filter_map(|field| field.value(scope, links).map(|value| (field.name(), value)))
            .collect()
    }
}

#[cfg(test)]
#[path = "record.test.rs"]
mod tests;
