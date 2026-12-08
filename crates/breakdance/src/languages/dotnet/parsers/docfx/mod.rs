//! The DocFX reader: the `api/*.html` type pages that `docfx build` writes, one per class, struct,
//! interface, enum or delegate.

/// One DocFX type page: its spec, and the views that give its values their .NET meaning.
pub(in crate::languages::dotnet) mod page;
