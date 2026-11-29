//! Rustdoc JSON conversion of unknown.

use serde_json::Value;

use super::*;

impl Ctx<'_> {
    pub(crate) fn unknown(&self, what: &str, v: &Value) -> String {
        self.note(None, format!("unknown {what} shape: {v}"));
        format!("?{what}")
    }
}
