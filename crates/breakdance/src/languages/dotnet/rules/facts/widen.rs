//! Which changes of a .NET type keep existing code compiling. C# converts a value implicitly
//! only where the language defines an implicit conversion, so a change to a type that the old
//! type converts to changes nothing for code that passes or stores values of the old type.

/// The C# keyword of a type text, with the `System` names of the built-in value types mapped to
/// their keywords. Any other text is returned as it is.
fn keyword(text: &str) -> &str {
    let name = text.trim();
    let name = name.strip_prefix("System.").unwrap_or(name);
    match name {
        "Boolean" => "bool",
        "Byte" => "byte",
        "SByte" => "sbyte",
        "Char" => "char",
        "Decimal" => "decimal",
        "Double" => "double",
        "Single" => "float",
        "Int16" => "short",
        "UInt16" => "ushort",
        "Int32" => "int",
        "UInt32" => "uint",
        "Int64" => "long",
        "UInt64" => "ulong",
        "IntPtr" => "nint",
        "UIntPtr" => "nuint",
        other => other,
    }
}

/// The numeric types that a value of `from` converts to implicitly, per the C# specification's
/// implicit numeric conversions, with `nint` and `nuint` for the native-sized integers.
fn implicit_numeric(from: &str, to: &str) -> bool {
    let targets: &[&str] = match from {
        "sbyte" => &["short", "int", "long", "float", "double", "decimal", "nint"],
        "byte" => &[
            "short", "ushort", "int", "uint", "long", "ulong", "float", "double", "decimal",
            "nint", "nuint",
        ],
        "short" => &["int", "long", "float", "double", "decimal", "nint"],
        "ushort" => &[
            "int", "uint", "long", "ulong", "float", "double", "decimal", "nuint",
        ],
        "int" => &["long", "float", "double", "decimal", "nint"],
        "uint" => &["long", "ulong", "float", "double", "decimal", "nuint"],
        "long" => &["float", "double", "decimal"],
        "ulong" => &["float", "double", "decimal"],
        "char" => &[
            "ushort", "int", "uint", "long", "ulong", "float", "double", "decimal",
        ],
        "float" => &["double"],
        "nint" => &["long"],
        "nuint" => &["ulong"],
        _ => &[],
    };
    targets.contains(&to)
}

/// Whether a value of the type `from` converts implicitly to the type `to`, with the same type
/// or a built-in numeric widening.
fn converts(from: &str, to: &str) -> bool {
    let (from, to) = (keyword(from), keyword(to));
    from == to || implicit_numeric(from, to)
}

/// Whether every argument that the old parameter type accepts is also accepted by the new one:
/// the same type, a built-in numeric widening, or the same type made nullable (`int` to `int?`,
/// or an annotation added to a reference type).
pub(crate) fn argument_widens(old: &str, new: &str) -> bool {
    converts(old, new.strip_suffix('?').unwrap_or(new))
}

#[cfg(test)]
#[path = "widen.test.rs"]
mod tests;
