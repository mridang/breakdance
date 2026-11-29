use super::UnknownWord;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

string_enum! {
    /// SCIP `Kind` names, as written in scip.proto. Static methods are `Method` plus the
    /// `static` modifier, never a kind of their own.
    pub enum SymbolKind {
        Class = "Class",
        Interface = "Interface",
        Trait = "Trait",
        Protocol = "Protocol",
        Struct = "Struct",
        Enum = "Enum",
        EnumMember = "EnumMember",
        Union = "Union",
        Extension = "Extension",
        Mixin = "Mixin",
        TypeAlias = "TypeAlias",
        Field = "Field",
        Property = "Property",
        Getter = "Getter",
        Setter = "Setter",
        Constant = "Constant",
        Variable = "Variable",
        Constructor = "Constructor",
        Method = "Method",
        Function = "Function",
        Macro = "Macro",
        Attribute = "Attribute",
        AssociatedType = "AssociatedType",
        Subscript = "Subscript",
        Delegate = "Delegate",
        Event = "Event",
        Module = "Module",
        Namespace = "Namespace",
        Package = "Package",
        Parameter = "Parameter",
    }
}
