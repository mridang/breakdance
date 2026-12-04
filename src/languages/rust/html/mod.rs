//! The rustdoc HTML adapter: reads the pages `cargo doc` writes into a snapshot.
//!
//! Each page is read into typed objects. `Head` names the page (its kind, module, item name and
//! version). `ItemPage` and `ModulePage` read the declared content of an item or a module, through
//! page objects that wrap the element they read: `Declaration`, `FieldList`, `VariantList`,
//! `ImplBlock`, `AssocItem` and the rest. What a page yields is a `Draft` per symbol: a `Symbol`
//! plus its Rust-only `Extras`, which `ext.rs` turns into the symbol's `ext` map.

mod adapt;
mod apply_callable;
mod assoc;
mod assoc_const;
mod assoc_type;
mod attribute;
mod callable;
mod declaration;
mod declared;
mod deprecation;
mod dialect;
mod draft;
mod ext;
mod extras;
mod fields;
mod generic;
mod head;
mod head_read;
mod impl_block;
mod impl_block_trait;
mod impl_header;
mod impl_scope;
mod impls;
mod item_constant;
mod item_fill;
mod item_kind;
mod item_page;
mod module_page;
mod names;
mod node;
mod node_text;
mod param_list;
mod reading;
mod reexport;
mod rust_sig;
mod scope;
mod self_param;
mod skip;
mod stripped;
mod supertraits;
mod text;
mod text_args;
mod text_split;
mod trait_impl;
mod type_item;
mod type_ref;
mod type_trait;
mod variants;
mod where_clause;

pub(crate) use adapt::adapt;
