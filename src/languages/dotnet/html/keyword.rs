//! The C# keyword types as displayed text names them, with their CLR uids.

/// A word of displayed type text, which may be a C# keyword type such as `int`.
pub(crate) struct Keyword<'a>(pub(crate) &'a str);

impl Keyword<'_> {
    /// The CLR uid of the keyword type, or `None` when the word is not one.
    pub(crate) fn clr(&self) -> Option<&'static str> {
        Some(match self.0 {
            "bool" => "System.Boolean",
            "byte" => "System.Byte",
            "sbyte" => "System.SByte",
            "char" => "System.Char",
            "decimal" => "System.Decimal",
            "double" => "System.Double",
            "float" => "System.Single",
            "int" => "System.Int32",
            "uint" => "System.UInt32",
            "long" => "System.Int64",
            "ulong" => "System.UInt64",
            "short" => "System.Int16",
            "ushort" => "System.UInt16",
            "nint" => "System.IntPtr",
            "nuint" => "System.UIntPtr",
            "object" | "dynamic" => "System.Object",
            "string" => "System.String",
            "void" => "System.Void",
            _ => return None,
        })
    }
}
