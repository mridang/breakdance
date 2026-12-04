//! Reads nullability context and annotations from raw attributes.

use crate::languages::dotnet::raw::attrs::RawAttr;

pub(crate) fn nullable_context(attrs: &[RawAttr]) -> Option<u8> {
    attrs
        .iter()
        .find(|a| a.ty.ends_with("NullableContextAttribute"))
        .and_then(|a| a.arguments.first())
        .and_then(|a| a.value.parse().ok())
}

pub(crate) fn annotation(a: &RawAttr) -> String {
    let args: Vec<String> = a.arguments.iter().map(|x| x.value.clone()).collect();
    if args.is_empty() {
        a.ty.clone()
    } else {
        format!("{}({})", a.ty, args.join(", "))
    }
}

pub(crate) fn is_compiler_noise(a: &RawAttr) -> bool {
    a.ty.starts_with("System.Runtime.CompilerServices.")
        && (a.ty.ends_with("NullableAttribute")
            || a.ty.ends_with("NullableContextAttribute")
            || a.ty.ends_with("CompilerGeneratedAttribute"))
}
