//! TypeDoc HTML reading. A dialect reads each page through page objects (`Declaration`,
//! `MemberSection`, `SignatureSlot`, `ClassPage`...) that wrap the elements they read and yield
//! typed values (`SigText`, `DocText`, `RelationNote`...), never JSON. `HtmlAdapter` turns the
//! entries into symbols through the `ctx` context, and `Ext` is the one place `ext` is written.

mod accessor_pair;
mod adapter;
mod call_signatures;
mod class_page;
mod ctx;
mod declaration;
mod description;
mod dialect;
mod doc_text;
mod element;
mod ext;
mod function_page;
mod hierarchy;
mod index_signature;
mod labels;
mod member_section;
mod object;
mod page_header;
mod page_kind;
mod param_text;
mod relation;
mod scope;
mod sig_close;
mod sig_scan;
mod sig_text;
mod signature_entry;
mod signature_slot;
mod slot;
mod sources_aside;
mod super_ref;
mod ts_sig;
mod type_params;
mod value_page;

pub(crate) use adapter::HtmlAdapter;
