//! The name context of one conversion: the entry library's prefix, the ids of the declarations and
//! the libraries the referenced types come from.

use super::helpers::{Obj, s};
use std::collections::BTreeMap;

/// What a conversion knows about the names in the dump.
pub(super) struct Ctx {
    /// Declared name to the id it resolves to.
    pub(super) names: BTreeMap<String, String>,
    /// The id prefix of the entry library, `package:<pkg>/<entry>`.
    pub(super) prefix: String,
    /// The package being converted.
    pub(super) package: String,
    /// Every type the public API names, with the libraries that declare a type of that name.
    pub(super) libs: BTreeMap<String, Vec<String>>,
}

impl Ctx {
    /// The id of a top-level declaration named `name` in the entry library.
    pub(super) fn top_id(&self, name: &str) -> String {
        format!("{}#{}", self.prefix, name)
    }
}

/// Id of a top-level declaration. Exported ones are keyed by the entry library, as consumers
/// import them. Hidden ones are keyed by the library that declares them, since the entry does not
/// name them.
pub(super) fn top_level_id(sec: &str, d: &Obj, name: &str, ctx: &Ctx) -> String {
    if sec == "hidden" {
        format!(
            "{}#{}",
            s(d, "declaredIn").unwrap_or(ctx.prefix.as_str()),
            name
        )
    } else {
        ctx.top_id(name)
    }
}
