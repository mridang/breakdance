//! The Java facts the breakage rules read, loaded from one snapshot of the IR. These are the
//! derived relations of the Cozo rule set (`pubsym`, `jmem`, `anc`, `canon`) rebuilt over the
//! typed `ir_` tables: a symbol's container is its `parent_name`, its supertypes are the
//! `ir_relation` rows resolved through `ir_type`, and its modifiers are `ir_modifier`.

mod access;
mod change;
mod distinct;
mod graph;
mod groups;
mod load;
mod member;
mod side;
mod sql;
mod sym;

pub(crate) use change::Change;
pub(crate) use distinct::Distinct;
pub(crate) use member::Member;
pub(crate) use side::Side;
pub(crate) use sym::Sym;
