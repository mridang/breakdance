//! One signature read from a member section or a function page, with everything read beside it.

use super::doc_text::DocText;
use super::relation::RelationNote;
use super::sig_text::SigText;
use super::signature_slot::SignatureSlot;
use crate::model::Location;

/// One signature: its kind, parsed text, doc comment, location, relation notes and defaults.
pub(crate) struct SignatureEntry {
    /// The `tsd-kind-*` class of the name, or the kind a leading `get`, `set` or `new` implies.
    pub(crate) kind: Option<String>,
    pub(crate) sig: SigText,
    pub(crate) doc: DocText,
    pub(crate) location: Option<Location>,
    pub(crate) relations: Vec<RelationNote>,
    pub(crate) defaults: Vec<(String, String)>,
}

impl SignatureEntry {
    /// Whether the signature is a getter or setter, which merge into one property.
    pub(crate) fn is_accessor(&self) -> bool {
        matches!(
            self.kind.as_deref(),
            Some(SignatureSlot::GET | SignatureSlot::SET)
        )
    }

    /// The kind of entry a member signature becomes, once accessors are merged out.
    pub(crate) fn member_kind(&self) -> &'static str {
        match self.kind.as_deref() {
            Some(SignatureSlot::ENUM_MEMBER) => "enum_case",
            Some(SignatureSlot::CONSTRUCTOR) => "constructor",
            Some(SignatureSlot::PROPERTY) => "property",
            _ if self.sig.params.is_some() => "method",
            _ => "property",
        }
    }
}
