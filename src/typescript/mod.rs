//! The TypeScript language adapter: reads TypeDoc HTML pages into snapshots and exposes the
//! TypeScript rules.

mod html;
pub mod parser;
pub mod rules;

use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::*;
use anyhow::{Result, bail, ensure};
use scraper::{ElementRef, Html, Selector};
use serde_json::json;
use std::collections::HashSet;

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
