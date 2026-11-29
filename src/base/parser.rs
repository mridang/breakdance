//! The contract that every language parser implements to turn its inputs into a snapshot.

use crate::adapters::InputFormat;
use crate::model::Snapshot;
use anyhow::Result;

/// A language adapter that turns one or more input documents into a snapshot.
pub trait LanguageParser {
    /// Lists the input formats this language accepts.
    fn formats(&self) -> &'static [InputFormat];

    /// Parses the inputs, given in one format, into a snapshot or fails with the reason.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot>;
}
