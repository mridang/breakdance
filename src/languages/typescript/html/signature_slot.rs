//! One signature slot of a member or function page: the element that names the signature and the
//! element that holds its description.

use super::description::Description;
use super::doc_text::DocText;
use super::element::Element;
use super::sig_text::SigText;
use super::signature_entry::SignatureEntry;

/// The `tsd-kind-*` classes of signatures, which TypeDoc prints on the signature's name.
pub(crate) struct SignatureSlot<'a> {
    scope: Element<'a>,
    sig: Element<'a>,
}

impl<'a> SignatureSlot<'a> {
    pub(crate) const GET: &'static str = "tsd-kind-get-signature";
    pub(crate) const SET: &'static str = "tsd-kind-set-signature";
    pub(crate) const CONSTRUCTOR: &'static str = "tsd-kind-constructor-signature";
    pub(crate) const PROPERTY: &'static str = "tsd-kind-property";
    pub(crate) const ENUM_MEMBER: &'static str = "tsd-kind-enum-member";

    /// A slot: `scope` holds the signature's description, `sig` names the signature.
    pub(crate) fn new(scope: Element<'a>, sig: Element<'a>) -> Self {
        Self { scope, sig }
    }

    /// Reads the signature; its description is the scope's `div.tsd-description`, else the scope.
    pub(crate) fn read(&self) -> SignatureEntry {
        let block = self
            .scope
            .child("div", Some("tsd-description"))
            .unwrap_or(self.scope);
        let desc = Description::new(block);
        let text = self.sig.text();
        let by_keyword = match text.split_once(' ').map(|(k, _)| k) {
            Some("get") => Some(Self::GET.to_string()),
            Some("set") => Some(Self::SET.to_string()),
            Some("new") => Some(Self::CONSTRUCTOR.to_string()),
            _ => None,
        };
        SignatureEntry {
            kind: self.kind().or(by_keyword),
            sig: SigText::parse(&text),
            doc: DocText::read(&desc.comments(), &desc.labels()),
            location: desc.aside().and_then(|a| a.location()),
            relations: desc.aside().map(|a| a.relations()).unwrap_or_default(),
            defaults: desc.param_defaults(),
        }
    }

    /// The `tsd-kind-*` class of the signature's name, e.g. `tsd-kind-property`.
    fn kind(&self) -> Option<String> {
        self.sig
            .select("span")
            .into_iter()
            .flat_map(|s| {
                s.node()
                    .value()
                    .classes()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .find(|c| {
                c.starts_with("tsd-kind-")
                    && c != "tsd-kind-parameter"
                    && c != "tsd-kind-type-parameter"
            })
    }
}
