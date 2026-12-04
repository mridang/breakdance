//! One parameter of a rendered signature: its name, kind, annotation and default.

use super::arg_kind::ArgKind;
use crate::base::html::Brackets;

/// One parameter of a rendered signature. Its annotation and default stay text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::languages::python) struct Parameter {
    pub(in crate::languages::python) name: String,
    pub(in crate::languages::python) kind: ArgKind,
    pub(in crate::languages::python) annotation: Option<String>,
    pub(in crate::languages::python) default: Option<String>,
}

impl Parameter {
    /// Reads `name: annotation = default` for a parameter of `kind`. A missing part is `None`.
    pub(super) fn from_text(text: &str, kind: ArgKind) -> Self {
        let scan = Brackets::default();
        let (head, default) = match scan.find_top(text, "=") {
            Some(i) => (&text[..i], Some(text[i + 1..].trim().to_string())),
            None => (text, None),
        };
        let (name, annotation) = match scan.find_top(head, ":") {
            Some(i) => (&head[..i], Some(head[i + 1..].trim().to_string())),
            None => (head, None),
        };
        Parameter {
            name: name.trim().to_string(),
            kind,
            annotation: annotation.filter(|a| !a.is_empty()),
            default: default.filter(|d| !d.is_empty()),
        }
    }
}
