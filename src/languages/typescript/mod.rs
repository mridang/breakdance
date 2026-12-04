//! The TypeScript language adapter: reads TypeDoc HTML pages into snapshots and exposes the
//! TypeScript rules. The pages are read through the element wrapper `node`, the signature text
//! readers in `signature` and the page readers (`class_page`, `function_page`, `value_page`,
//! `namespace_page`), which share `declaration` and build the typed `model`. `convert` builds the
//! snapshot and `ext` is the one place a symbol's `ext` map is written.

/// The class, interface and enum page reader.
mod class_page;
/// Builds the snapshot from the entries the page readers produce.
mod convert;
/// The shared page reads: comments, asides, signatures, overloads, supertypes and slots.
mod declaration;
/// The single place that writes a symbol's `ext` value.
mod ext;
/// The function page reader.
mod function_page;
/// The TypeDoc page model: headers, labels, doc comments, relations and entry data.
mod model;
/// The namespace and module page reader.
mod namespace_page;
/// The element wrapper the page readers query.
mod node;
/// The TypeDoc HTML parser and the `LanguageParser` it implements.
pub mod parser;
/// The TypeScript breakage rules.
pub mod rules;
/// The signature text readers: parameters, types, type parameters and bracket scanning.
mod signature;
/// The value page reader: variables, constants and type aliases.
mod value_page;

use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::*;
use anyhow::{Result, ensure};

/// The TypeScript implementation of the language parser contract, accepting TypeDoc HTML input.
pub struct TypescriptParser;

impl LanguageParser for TypescriptParser {
    /// TypeScript accepts TypeDoc HTML pages.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more TypeDoc HTML pages into a TypeScript snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "typescript has no {format:?} input"
        );
        parser::adapt_html(inputs)
    }
}
