//! The values one record read, keyed by the field names the spec gives them.

use super::value::Value;
use std::collections::BTreeMap;

/// The values of one record, by field name. A field with no value is absent.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Values(BTreeMap<&'static str, Value>);

impl Values {
    /// The value of a field, or none when the field had no value.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.0.get(name)
    }

    /// The text of a text field, or none when the field is absent or holds another kind of value.
    pub fn text(&self, name: &str) -> Option<&str> {
        match self.0.get(name) {
            Some(Value::Text(text)) => Some(text),
            _ => None,
        }
    }

    /// The texts of a list field, in document order. Empty when the field is absent.
    pub fn list(&self, name: &str) -> &[String] {
        match self.0.get(name) {
            Some(Value::List(items)) => items,
            _ => &[],
        }
    }

    /// Whether a flag field matched. False when the field is absent.
    pub fn flag(&self, name: &str) -> bool {
        matches!(self.0.get(name), Some(Value::Flag(true)))
    }
}

impl FromIterator<(&'static str, Value)> for Values {
    /// Collects named values; a later value for the same name replaces an earlier one.
    fn from_iter<I: IntoIterator<Item = (&'static str, Value)>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

#[cfg(test)]
#[path = "values.test.rs"]
mod tests;
