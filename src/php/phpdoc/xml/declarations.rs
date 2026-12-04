//! The declarations of a project grouped by what they declare, and the first class-like
//! declaration of each name.

use super::declaration::Declaration;
use super::project::Project;
use crate::model::Unresolved;
use std::collections::BTreeSet;

/// The class-like, function and constant declarations of the project, in document order.
pub(crate) struct Declarations<'a> {
    classes: Vec<Declaration<'a>>,
    functions: Vec<Declaration<'a>>,
    constants: Vec<Declaration<'a>>,
}

impl<'a> Declarations<'a> {
    /// Groups the declarations of every file of the project.
    pub(crate) fn collect(project: &Project<'a>) -> Self {
        let mut found = Self {
            classes: vec![],
            functions: vec![],
            constants: vec![],
        };
        for decl in project.files().flat_map(|f| f.declarations()) {
            match decl.kind() {
                "class" | "interface" | "trait" | "enum" => found.classes.push(decl),
                "function" => found.functions.push(decl),
                "constant" => found.constants.push(decl),
                _ => {}
            }
        }
        found
    }

    /// The class-like declarations with each name kept once, the first one. A declaration with
    /// no name, and a repeated name, are recorded as unresolved.
    pub(crate) fn unique_classes(&self, unresolved: &mut Vec<Unresolved>) -> Vec<Declaration<'a>> {
        let mut seen = BTreeSet::new();
        let mut uniq = vec![];
        for decl in &self.classes {
            let fq = decl.full_name();
            if fq.is_empty() {
                unresolved.push(Unresolved {
                    symbol: None,
                    reason: format!("unnamed <{}> in {} skipped", decl.kind(), decl.file()),
                });
            } else if seen.insert(fq.to_ascii_lowercase()) {
                uniq.push(*decl);
            } else {
                unresolved.push(Unresolved {
                    symbol: Some(fq),
                    reason: "declared more than once in the input; first declaration kept".into(),
                });
            }
        }
        uniq
    }

    pub(crate) fn functions(&self) -> impl Iterator<Item = Declaration<'a>> + '_ {
        self.functions.iter().copied()
    }

    pub(crate) fn constants(&self) -> impl Iterator<Item = Declaration<'a>> + '_ {
        self.constants.iter().copied()
    }
}
