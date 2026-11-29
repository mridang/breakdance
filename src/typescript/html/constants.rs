//! Constants for reading TypeDoc HTML pages: kind words, member scopes and signature classes.

use super::*;

pub(crate) const KIND_WORDS: &[(&str, PageKind)] = &[
    ("Type Alias ", PageKind::TypeAlias),
    ("Class ", PageKind::Class),
    ("Interface ", PageKind::Interface),
    ("Enumeration ", PageKind::Enum),
    ("Function ", PageKind::Function),
    ("Variable ", PageKind::Variable),
    ("Namespace ", PageKind::Namespace),
    ("Module ", PageKind::Module),
];

/// Containers whose content is a member, not the page itself.
pub(crate) const MEMBER_SCOPES: &[&str] = &[
    "tsd-member",
    "tsd-member-group",
    "tsd-description",
    "tsd-signatures",
    "tsd-index-group",
    "tsd-hierarchy",
];

pub(crate) const K_GET: &str = "tsd-kind-get-signature";

pub(crate) const K_SET: &str = "tsd-kind-set-signature";

pub(crate) const K_CALL: &str = "tsd-kind-call-signature";

pub(crate) const K_CTOR: &str = "tsd-kind-constructor-signature";

pub(crate) const K_PROP: &str = "tsd-kind-property";

pub(crate) const K_ENUM: &str = "tsd-kind-enum-member";
