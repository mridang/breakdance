//! The accumulator the merge fills: symbols by id, the pending method and attribute entries, and
//! the aliases.

use super::context::Ctx;
use crate::base::html::Entry;
use crate::languages::ruby::dump::{RbSig, Scope};
use crate::model::{Symbol, Unresolved};
use std::collections::BTreeMap;

/// A method under construction: its YARD entry, under the owner and name it was pushed with.
pub(crate) struct MAcc<'a> {
    pub(crate) owner: String,
    pub(crate) name: String,
    pub(crate) stat: bool,
    pub(crate) yard: Option<&'a Entry<RbSig>>,
}

/// The fields an attribute's own YARD entries record: its scope, and whether a reader or a writer
/// entry declared it.
#[derive(Default)]
pub(crate) struct AttrFields {
    pub(crate) scope: Option<Scope>,
    pub(crate) read: bool,
    pub(crate) write: bool,
}

/// An attribute under construction: its reader and writer, the YARD methods behind them and the raw
/// fields it keeps.
#[derive(Default)]
pub(crate) struct AAcc<'a> {
    pub(crate) owner: String,
    pub(crate) name: String,
    pub(crate) stat: bool,
    pub(crate) read: bool,
    pub(crate) write: bool,
    pub(crate) methods: Vec<&'a Entry<RbSig>>,
    pub(crate) fields: AttrFields,
}

/// The state of one merge: the context, whether the input is HTML, the notes, and the symbols and
/// pending entries.
pub(crate) struct Merge<'a> {
    pub(crate) ctx: Ctx,
    pub(crate) html: bool,
    pub(crate) un: Vec<Unresolved>,
    pub(crate) syms: BTreeMap<String, Symbol>,
    pub(crate) macc: BTreeMap<String, MAcc<'a>>,
    pub(crate) aacc: BTreeMap<String, AAcc<'a>>,
    pub(crate) aliases: Vec<(String, String, String)>,
}

impl<'a> Merge<'a> {
    /// An empty merge over the context `ctx`, with the notes `un` already recorded.
    pub(crate) fn new(ctx: Ctx, html: bool, un: Vec<Unresolved>) -> Self {
        Self {
            ctx,
            html,
            un,
            syms: BTreeMap::new(),
            macc: BTreeMap::new(),
            aacc: BTreeMap::new(),
            aliases: vec![],
        }
    }
}

/// The separator between a type and a member in an id: `.` for a singleton member, `#` otherwise.
pub(crate) fn sep(stat: bool) -> &'static str {
    if stat { "." } else { "#" }
}
