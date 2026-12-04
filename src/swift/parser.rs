//! Entry points that read DocC HTML pages into a Swift snapshot.

use super::convert::build;
use super::html::{Finish, Graphs};
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, SourceInfo};
use anyhow::{Result, ensure};

/// The Swift implementation of the language parser contract, accepting DocC HTML pages.
pub struct SwiftParser;

impl LanguageParser for SwiftParser {
    /// Swift accepts DocC HTML only.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more DocC pages into a Swift snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "swift has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// HTML input: the pages DocC writes, rendered by a browser (the DocC static site is a script
/// shell; its declarations exist only after the client renderer has run).
///
/// Each symbol page (`.topictitle` with an eyebrow such as `Instance Method`) becomes one symbol.
/// Its path comes from the breadcrumb (`a.parent` items) plus the title, so the module is the
/// first breadcrumb item. The declaration is rebuilt as fragments from the token classes of the
/// rendered `pre.source`. `Conforms To` and `Inherits From` lists become supertype relationships
/// (resolved through the page links when the target is in the input), and a `Required` badge on a
/// protocol member becomes `requirementOf`. The pages become typed symbol graphs with synthetic
/// identifiers (`html:<Module>/<path>`) that go through the shared graph conversion, so
/// signatures, generics, deprecation and relationships apply unchanged.
///
/// What HTML cannot give is recorded in `ext["html_gaps"]` on the first symbol.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let graphs = Graphs::build(pages)?;
    let mut snap = build(&graphs)?;
    snap.source = SourceInfo {
        tool: "docc-html".into(),
        tool_version: None,
        format_version: None,
    };
    Finish::apply(&mut snap);
    Ok(snap)
}
