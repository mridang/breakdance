//! The DocC eyebrow of a page, which names the kind of symbol the page documents.

use super::declaration::Declaration;

/// The eyebrow words of a page.
pub(super) struct Eyebrow(String);

impl Eyebrow {
    pub(super) fn new(text: String) -> Self {
        Self(text)
    }

    /// The `swift.*` kind for the eyebrow, or `None` for pages that are not symbols (API
    /// collections, articles). An operator is a static method when its declaration says `static`,
    /// a free function when it has no parent, and a method otherwise.
    pub(super) fn kind(&self, nested: bool, declaration: &Declaration) -> Option<&'static str> {
        Some(match self.0.as_str() {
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
            "Operator" if !nested => "swift.func.op",
            "Operator" if declaration.has_word("static") => "swift.type.method",
            "Operator" => "swift.method",
            "Global Variable" | "Variable" | "Constant" | "Global Constant" => "swift.var",
            "Macro" => "swift.macro",
            _ => return None,
        })
    }
}
