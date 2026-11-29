//! The TypeScript language adapter: reads TypeDoc JSON and TypeDoc HTML pages into snapshots and exposes the TypeScript rules.

mod html;
mod json;
pub mod parser;
pub mod rules;

use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::*;
use anyhow::{Result, bail, ensure};
use scraper::{ElementRef, Html, Selector};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// The TypeScript implementation of the language parser contract, accepting TypeDoc JSON or HTML input.
pub struct TypescriptParser;

impl LanguageParser for TypescriptParser {
    /// TypeScript accepts TypeDoc JSON and TypeDoc HTML pages.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Json, InputFormat::Html]
    }

    /// Parses one TypeDoc JSON dump, or one or more TypeDoc HTML pages, into a TypeScript snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "typescript has no {format:?} input"
        );
        match (format, inputs) {
            (InputFormat::Json, [one]) => parser::adapt(one),
            (InputFormat::Json, _) => {
                bail!("typescript takes exactly one input, got {}", inputs.len())
            }
            _ => parser::adapt_html(inputs),
        }
    }
}
