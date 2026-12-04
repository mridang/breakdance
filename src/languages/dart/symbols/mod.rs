//! Builds the snapshot of one Dart package from the typed entries the HTML readers produce.

mod annotations;
mod base;
mod builder;
mod callable;
mod context;
mod docs;
mod ext;
mod facts;
mod fields;
mod members;
mod scope;
mod sections;
mod supertypes;
mod top_level;
mod type_ref;

pub(crate) use builder::Builder;
