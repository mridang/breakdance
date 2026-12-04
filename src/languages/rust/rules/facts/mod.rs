//! The facts the Rust breakage rules read: one snapshot as symbols, the pairs of both snapshots,
//! and the hits a rule reports.

mod attribute_query;
mod change;
mod hit;
mod member;
mod modifier_query;
mod parameter;
mod public_tree;
mod relation_query;
mod rows_by_symbol;
mod side;
mod symbol;
mod symbol_pair;
mod transition;
mod written_type;

pub use attribute_query::AttributeQuery;
pub use change::Change;
pub use hit::Hit;
pub use member::Member;
pub use modifier_query::ModifierQuery;
pub use parameter::Parameter;
pub use public_tree::PublicTree;
pub use relation_query::RelationQuery;
pub use rows_by_symbol::RowsBySymbol;
pub use side::{Side, SideRows};
pub use symbol::Symbol;
pub use symbol_pair::SymbolPair;
pub use transition::Transition;
pub use written_type::WrittenType;
