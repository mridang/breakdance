//! The page data a Go object keeps for the declarations it is parsed into.

use super::links::Links;

/// What a Go object keeps of its page blocks: its heading's data-kind, its declaration, any further
/// declaration blocks and the links resolved while reading them.
#[derive(Default)]
pub struct GoSig {
    pub data_kind: String,
    pub decl: Option<String>,
    pub extra: Vec<String>,
    pub links: Links,
}
