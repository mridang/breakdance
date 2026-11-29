//! The JSON shape of extractor dumps, as read from the Go extractor and from pkg.go.dev pages.

mod declarations;
mod members;

pub use declarations::{FieldSpec, TypeSpec, ValueSpec};
pub use members::{FuncSpec, NamedSpec, SignatureSpec};

use serde::Deserialize;

/// A whole extractor dump: the module, the build environment and the packages it covers.
#[derive(Deserialize)]
pub struct ExtractorDump {
    #[serde(default)]
    pub module: String,
    #[serde(default)]
    pub goos: String,
    #[serde(default)]
    pub goarch: String,
    #[serde(default)]
    pub tags: String,
    pub packages: Vec<PackageSpec>,
}

/// One package in an extractor dump, with its types, functions and values.
#[derive(Deserialize)]
pub struct PackageSpec {
    #[serde(rename = "importPath")]
    pub import_path: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub doc: String,
    #[serde(default)]
    pub visibility: String,
    #[serde(default)]
    pub types: Vec<TypeSpec>,
    #[serde(default)]
    pub funcs: Vec<FuncSpec>,
    #[serde(default)]
    pub values: Vec<ValueSpec>,
}
