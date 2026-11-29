//! Turns the decoded symbol graphs of one package into a snapshot: live symbols, ids, parents,
//! symbol records and relationships.

mod annotate;
mod callable;
mod declared;
mod deprecation;
mod disambiguator;
mod generics;
mod ids;
mod kind;
mod live;
mod lookup;
mod modifiers;
mod origin;
mod params;
mod parents;
mod property;
mod raw;
mod relations;
mod snapshot;
mod span;
mod supertype;
mod symbol;
mod symbols;
mod tail;
mod text;
mod types;

pub(crate) use snapshot::build;
pub(crate) use text::norm;
