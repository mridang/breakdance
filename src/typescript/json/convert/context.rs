//! The conversion context: symbol tables, source paths and the output being built.

use super::*;

pub(crate) struct Ctx<'a> {
    pub(crate) package: String,
    /// reflection id -> symbol id (first signature for callables)
    pub(crate) refl: HashMap<i64, String>,
    /// signature id -> symbol id
    pub(crate) sig: HashMap<i64, String>,
    pub(crate) nodes: HashMap<i64, &'a Value>,
    pub(crate) used: HashSet<String>,
    /// ids of non-callable symbols, for resolving `qualifiedName` targets
    pub(crate) paths: HashSet<String>,
    pub(crate) out: Vec<Symbol>,
    pub(crate) unresolved: Vec<Unresolved>,
    pub(crate) cur: Option<String>,
    /// Repo-relative source paths TypeDoc recorded (`symbolIdMap`, `files`).
    pub(crate) known_files: Vec<String>,
}
