//! The `constant-values.html` page javadoc writes: a summary table per class, one row per constant
//! field with its declaration, type and value.

use crate::base::html::Node;
use std::collections::BTreeMap;

/// The constant values of a build, keyed by `pkg.Type.NAME`.
#[derive(Default)]
pub(crate) struct Constants(BTreeMap<String, Constant>);

impl Constants {
    /// The constants of every constants page among the parsed pages, or none when no page is one.
    /// A constant listed twice keeps the value of the later page.
    pub(crate) fn read(roots: &[Node<'_>]) -> Option<Self> {
        let pages: Vec<Vec<(String, Constant)>> = roots
            .iter()
            .filter_map(|root| ConstantsPage::of(*root))
            .map(|page| page.rows())
            .collect();
        (!pages.is_empty()).then(|| Self(pages.into_iter().flatten().collect()))
    }

    /// The value of the constant `pkg.Type.NAME`, when a constants page lists it.
    pub(crate) fn get(&self, id: &str) -> Option<&Constant> {
        self.0.get(id)
    }
}

/// One constant as the constants page prints it.
pub(crate) struct Constant {
    /// The declared type, such as `String` or `long`.
    ty: String,
    /// The value as written in the source, such as `"x"` or `10L`.
    raw: String,
}

impl Constant {
    /// The value as the snapshot spells it, with the source literal undone: `"a\nb"` reads as the
    /// two-line text, `10L` as `10`, `1.5f` as `1.5` and `'c'` as `c`.
    pub(crate) fn literal(&self) -> String {
        let raw = self.raw.as_str();
        let quoted = |q: char| raw.len() >= 2 && raw.starts_with(q) && raw.ends_with(q);
        match self.ty.as_str() {
            "String" if quoted('"') => raw[1..raw.len() - 1]
                .replace("\\n", "\n")
                .replace("\\t", "\t")
                .replace("\\\"", "\"")
                .replace("\\\\", "\\"),
            "long" => raw.strip_suffix(['L', 'l']).unwrap_or(raw).to_string(),
            "float" => raw.strip_suffix(['f', 'F']).unwrap_or(raw).to_string(),
            "char" if raw.len() == 3 && quoted('\'') => raw[1..2].to_string(),
            _ => raw.to_string(),
        }
    }
}

/// A page that carries a constants summary.
#[derive(Clone, Copy)]
struct ConstantsPage<'a>(Node<'a>);

impl<'a> ConstantsPage<'a> {
    /// The section that makes a page a constants page.
    const SUMMARY: &'static str = "section.constants-summary";
    /// One table of constants, for one class.
    const TABLE: &'static str = "div.summary-table";
    /// The class of a table's header cells, which hold no constant.
    const HEADER: &'static str = "table-header";
    /// The code element in a row's first cell, whose id is the constant's id.
    const ID: &'static str = "code[id]";

    /// The page as a constants page, when it carries a constants summary.
    fn of(root: Node<'a>) -> Option<Self> {
        root.first(Self::SUMMARY).map(|_| Self(root))
    }

    /// Every constant of the page's tables. The cells of a table that are not headers come in
    /// rows of three: the declaration (with the id), the type and the value.
    fn rows(self) -> Vec<(String, Constant)> {
        self.0
            .all(Self::TABLE)
            .into_iter()
            .flat_map(|table| {
                let cells: Vec<Node<'a>> = table
                    .children()
                    .into_iter()
                    .filter(|c| !c.has_class(Self::HEADER))
                    .collect();
                cells.chunks(3).filter_map(Self::row).collect::<Vec<_>>()
            })
            .collect()
    }

    /// One row of three cells, or none when the first cell names no constant.
    fn row(cells: &[Node<'a>]) -> Option<(String, Constant)> {
        let [declaration, _, value] = cells else {
            return None;
        };
        let id = declaration.first(Self::ID)?.attr("id").unwrap_or_default();
        let ty = declaration
            .text()
            .split(' ')
            .next_back()
            .unwrap_or_default()
            .to_string();
        Some((
            id.to_string(),
            Constant {
                ty,
                raw: value.text(),
            },
        ))
    }
}
