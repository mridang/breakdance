//! Constants: TypeDoc kind bit flags, the supported schema major and the known type-node names.

pub(crate) const SUPPORTED_MAJOR: u64 = 2;

pub(crate) const NAMESPACE: u64 = 4;

pub(crate) const MODULE: u64 = 2;

pub(crate) const ENUM: u64 = 8;

pub(crate) const ENUM_MEMBER: u64 = 16;

pub(crate) const VARIABLE: u64 = 32;

pub(crate) const FUNCTION: u64 = 64;

pub(crate) const CLASS: u64 = 128;

pub(crate) const INTERFACE: u64 = 256;

pub(crate) const CONSTRUCTOR: u64 = 512;

pub(crate) const PROPERTY: u64 = 1024;

pub(crate) const METHOD: u64 = 2048;

pub(crate) const CONSTRUCTOR_SIGNATURE: u64 = 16384;

pub(crate) const ACCESSOR: u64 = 262144;

pub(crate) const TYPE_ALIAS: u64 = 2097152;

pub(crate) const REFERENCE: u64 = 4194304;

pub(crate) const KNOWN_TYPES: &[&str] = &[
    "intrinsic",
    "literal",
    "reference",
    "array",
    "union",
    "intersection",
    "tuple",
    "namedTupleMember",
    "optional",
    "rest",
    "reflection",
    "conditional",
    "mapped",
    "indexedAccess",
    "typeOperator",
    "templateLiteral",
    "predicate",
    "query",
    "inferred",
    "unknown",
];
