//! The shape of package dumps, as built from pkg.go.dev pages.

mod declarations;
mod members;

pub use declarations::{FieldSpec, TypeSpec, ValueSpec};
pub use members::{FuncSpec, NamedSpec, SignatureSpec};

/// A whole dump: the module, the build environment and the packages it covers.
pub struct Dump {
    pub module: String,
    pub goos: String,
    pub goarch: String,
    pub tags: String,
    pub packages: Vec<PackageSpec>,
}

/// One package in an extractor dump, with its types, functions and values.
pub struct PackageSpec {
    pub import_path: String,
    pub name: String,
    pub doc: String,
    pub visibility: String,
    pub types: Vec<TypeSpec>,
    pub funcs: Vec<FuncSpec>,
    pub values: Vec<ValueSpec>,
}
