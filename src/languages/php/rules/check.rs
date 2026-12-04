//! The checks a rule runs and the groups of symbols that some of them apply to.

use crate::ir::vocab::{Modifier, SymbolKind};

/// The symbol groups that `BecameInternal` applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    ClassLike,
    Property,
    Function,
}

/// What a rule compares. Each variant is one detector family, instantiated once per kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Check {
    /// An ancestor of a class-like symbol, direct or inherited, is gone from the new snapshot.
    AncestorRemoved,
    /// A symbol of kind `from` is now kind `to`; the detail is the new kind word.
    KindChanged { from: SymbolKind, to: SymbolKind },
    /// A symbol of `kind` gains `modifier`.
    ModifierAdded {
        kind: SymbolKind,
        modifier: Modifier,
    },
    /// A symbol of the group gains `@internal`.
    BecameInternal(Group),
    /// The value text of a non-private constant differs.
    ConstantValueChanged,
    /// Visibility of a symbol of `kind` is reduced (public > protected > private).
    VisibilityReduced(SymbolKind),
    /// The default value of a property differs; no value and `null` are the same.
    PropertyDefaultChanged,
    /// A symbol of `kind` switches between static and instance.
    ScopeChanged(SymbolKind),
    /// The native type of a property differs.
    PropertyTypeChanged,
    /// A parameter moves between by-value and by-reference, matched by position.
    ParameterByReferenceChanged,
    /// The old callable had parameters the new one no longer declares; the detail names them.
    ParameterRemoved,
    /// The new callable declares a required parameter past the old parameter list.
    ParameterAddedRequired,
    /// A parameter that was optional in the old callable is required in the new one.
    ParameterBecameRequired,
    /// A method appears in an interface that did not declare it before.
    InterfaceMethodAdded,
    /// A parameter of the same name switches between variadic and fixed.
    ParameterKindChanged,
    /// A parameter type changes, other than adding `|null`.
    ParameterTypeChanged,
    /// A callable starts or stops returning by reference.
    ReturnByReferenceChanged,
    /// A declared return type is dropped, or widened (adding `|null` narrows nothing).
    ReturnTypeChanged,
}
