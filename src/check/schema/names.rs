//! Table and column names of the reachability schema, and the constants that name edge kinds,
//! rules and walk limits.

use sea_query::Iden;

#[derive(Iden, Clone, Copy)]
/// Columns of the symbol table.
pub enum Symbol {
    Table,
    Id,
    Kind,
    Name,
    Visibility,
    Internal,
    Marked,
    ParentId,
}

#[derive(Iden, Clone, Copy)]
/// Columns of the node table: a type node with its text, origin and allow flag.
pub enum Node {
    Table,
    Id,
    Text,
    Origin,
    Allowed,
}

#[derive(Iden, Clone, Copy)]
/// Columns of the edge table.
pub enum Edge {
    Table,
    A,
    B,
    Kind,
}

#[derive(Iden, Clone, Copy)]
/// Symbols visible from the root: public or protected, not internal, with visible ancestors.
pub enum BasePublic {
    Table,
    Id,
}

#[derive(Iden, Clone, Copy)]
/// The public-API symbols.
pub enum ApiSym {
    Table,
    Id,
}

#[derive(Iden, Clone, Copy)]
/// Symbols that are not public API.
pub enum HiddenSym {
    Table,
    Id,
}

#[derive(Iden, Clone, Copy)]
/// Node and rule pairs that the walk reports.
pub enum LeakTarget {
    Table,
    NodeId,
    Rule,
}

#[derive(Iden, Clone, Copy)]
/// The single-row run configuration.
pub enum Config {
    Table,
    Explicit,
}

/// Edge kind: a symbol to one of its visible members.
pub const KIND_MEMBER: &str = "member";
/// Edge kind: a symbol to a type it names directly.
pub const KIND_MENTION: &str = "mention";
/// Edge kind: a type to one of its generic arguments.
pub const KIND_ARG: &str = "arg";
/// Rule name of a dependency leak.
pub const RULE_DEPENDENCY_LEAK: &str = "dependency_leak";
/// Rule name of an internal leak.
pub const RULE_INTERNAL_LEAK: &str = "internal_leak";
/// Separates node ids in a walk's path (ASCII unit separator).
pub const PATH_SEPARATOR_CODE: i32 = 31;
/// Depth bound of the walk.
pub const MAX_DEPTH: i32 = 12;
