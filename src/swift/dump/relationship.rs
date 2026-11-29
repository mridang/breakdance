//! One relationship between two symbols of a symbol graph.

use serde::Deserialize;
use serde_json::Value;

/// A relationship record: the source symbol, the target, and the kind that links them.
#[derive(Deserialize)]
pub(crate) struct Rel {
    /// The relationship kind, such as `memberOf` or `conformsTo`.
    #[serde(default)]
    pub(crate) kind: String,
    /// The USR of the symbol the relationship starts from.
    #[serde(default)]
    pub(crate) source: String,
    /// The USR of the symbol it points to.
    #[serde(default)]
    pub(crate) target: String,
    /// The name to use when the target is not in the input.
    #[serde(default, rename = "targetFallback")]
    pub(crate) fallback: Option<String>,
    /// The constraints under which the relationship holds.
    #[serde(default, rename = "swiftConstraints")]
    pub(crate) constraints: Option<Value>,
    /// The relationship as the tool wrote it (kept in `ext["swift_relationships"]`).
    #[serde(skip)]
    pub(crate) raw: Value,
}
