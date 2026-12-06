//! One value a spec field produced: text, a list of texts, or a flag.

/// The value of one field: the text it read, the texts of each element it matched, or whether it
/// matched anything.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// The text of one element.
    Text(String),
    /// The text of each matched element, in document order.
    List(Vec<String>),
    /// Whether the field's selector matched.
    Flag(bool),
}

#[cfg(test)]
#[path = "value.test.rs"]
mod tests;
