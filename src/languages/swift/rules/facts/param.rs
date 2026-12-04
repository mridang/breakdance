//! How a Swift parameter is passed, and one parameter matched across a public pair.

use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::param::Param;

/// The Swift facts of a parameter: whether it is passed `inout` or is variadic.
pub(crate) trait Passing {
    /// Whether the parameter is passed by reference (`inout`) or out.
    fn is_by_reference(&self) -> bool;

    /// Whether the parameter is variadic, so it takes any number of arguments.
    fn is_variadic(&self) -> bool;
}

impl Passing for Param {
    fn is_by_reference(&self) -> bool {
        matches!(self.kind(), "by_ref" | "out")
    }

    fn is_variadic(&self) -> bool {
        self.kind() == "variadic"
    }
}

/// One parameter present on both sides of a public pair under the same position and name.
#[derive(Clone, Copy)]
pub(crate) struct ParamPair<'a> {
    /// The symbol that declares the parameter, as it was and as it is.
    pub(crate) symbol: SymbolPair<'a>,
    /// The parameter as the old snapshot had it.
    pub(crate) old: &'a Param,
    /// The parameter as the new snapshot has it.
    pub(crate) new: &'a Param,
}

impl ParamPair<'_> {
    /// A hit at the new symbol that names the parameter in `{name}`.
    pub(crate) fn hit(self) -> Hit {
        Hit::at(self.symbol.new).with("name", self.new.name())
    }

    /// Whether the parameter changed how it is passed between a value and a by-value kind, such
    /// as labelled to variadic. A by-reference parameter is compared by reference instead.
    pub(crate) fn kind_changed(self) -> bool {
        !self.old.is_by_reference()
            && !self.new.is_by_reference()
            && self.old.kind() != self.new.kind()
    }

    /// Whether the parameter started or stopped being passed by reference.
    pub(crate) fn reference_changed(self) -> bool {
        self.old.is_by_reference() != self.new.is_by_reference()
    }
}
