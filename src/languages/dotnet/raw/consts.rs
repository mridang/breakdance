//! Keyword lists that recognise C# modifiers, visibility and value types.

pub(crate) const VIS: &[&str] = &["public", "protected", "internal", "private"];

pub(crate) const MODS: &[&str] = &[
    "static", "abstract", "virtual", "override", "sealed", "const", "readonly", "new", "extern",
    "partial", "async", "unsafe", "volatile", "required", "file", "ref",
];

/// Common value types, so a missing `?` on them is not read as not-annotated.
pub(crate) const VALUE_TYPES: &[&str] = &[
    "System.Boolean",
    "System.Byte",
    "System.SByte",
    "System.Char",
    "System.Decimal",
    "System.Double",
    "System.Single",
    "System.Int16",
    "System.Int32",
    "System.Int64",
    "System.UInt16",
    "System.UInt32",
    "System.UInt64",
    "System.Int128",
    "System.UInt128",
    "System.IntPtr",
    "System.UIntPtr",
    "System.Half",
    "System.Guid",
    "System.DateTime",
    "System.DateTimeOffset",
    "System.TimeSpan",
    "System.DateOnly",
    "System.TimeOnly",
    "System.ValueTuple",
    "System.Nullable",
    "System.Void",
];
