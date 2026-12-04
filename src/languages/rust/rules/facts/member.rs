//! A member of a public container, such as a method of a trait or a variant of an enum.

use super::{Hit, Symbol, SymbolPair};

/// A member symbol together with the container pair it belongs to.
pub struct Member<'a> {
    pub container: SymbolPair<'a>,
    pub symbol: &'a Symbol,
}

impl<'a> Member<'a> {
    /// The hit for this member: it names the container and carries the member's name.
    pub fn hit(&self) -> Hit {
        Hit::at(
            self.symbol,
            self.container.new.qualified(),
            self.symbol.name(),
        )
    }
}
