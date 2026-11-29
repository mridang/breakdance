//! The DocC eyebrow words mapped to the `swift.*` kinds the JSON path uses.

/// The `swift.*` kind for a DocC eyebrow, or `None` for pages that are not symbols (API
/// collections, articles). An operator is a static method when its declaration says `static`,
/// a free function when it has no parent, and a method otherwise.
pub(super) fn kind_for(eyebrow: &str, has_parent: bool, decl: &str) -> Option<&'static str> {
    Some(match eyebrow {
        "Framework" => "module",
        "Structure" => "swift.struct",
        "Class" | "Actor" => "swift.class",
        "Enumeration" => "swift.enum",
        "Protocol" => "swift.protocol",
        "Case" => "swift.enum.case",
        "Associated Type" => "swift.associatedtype",
        "Type Alias" => "swift.typealias",
        "Initializer" => "swift.init",
        "Instance Method" => "swift.method",
        "Type Method" => "swift.type.method",
        "Instance Property" => "swift.property",
        "Type Property" => "swift.type.property",
        "Instance Subscript" => "swift.subscript",
        "Type Subscript" => "swift.type.subscript",
        "Function" => "swift.func",
        "Operator" if !has_parent => "swift.func.op",
        "Operator" if decl.split_whitespace().any(|w| w == "static") => "swift.type.method",
        "Operator" => "swift.method",
        "Global Variable" | "Variable" | "Constant" | "Global Constant" => "swift.var",
        "Macro" => "swift.macro",
        _ => return None,
    })
}
