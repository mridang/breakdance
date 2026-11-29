use crate::adapters::InputFormat;
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
pub struct Missing {
    pub path: String,
    pub total: usize,
    pub missing: usize,
    pub example: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub revision: i64,
    pub language: String,
    pub format: InputFormat,
    pub tool: String,
    pub sha256: String,
    pub created_at: String,
    /// Values examined: JSON leaves or HTML text nodes.
    pub examined: usize,
    pub missing: Vec<Missing>,
}

impl Report {
    pub fn missing_values(&self) -> usize {
        self.missing.iter().map(|m| m.missing).sum()
    }

    pub fn text(&self, examples: usize) -> String {
        let unit = match self.format {
            InputFormat::Json => "JSON leaves",
            InputFormat::Html => "HTML text nodes",
            InputFormat::Xml => "XML nodes",
        };
        let mut out = String::new();
        let _ = writeln!(
            out,
            "{} (revision {}): {} of {} {unit} unrepresented, in {} path(s)",
            self.language,
            self.revision,
            self.missing_values(),
            self.examined,
            self.missing.len()
        );
        let _ = writeln!(
            out,
            "  tool {}, sha256 {}, stored {}",
            self.tool, self.sha256, self.created_at
        );
        for m in self.missing.iter().take(examples) {
            let _ = writeln!(
                out,
                "  {}  {}/{}  e.g. {:?}",
                m.path, m.missing, m.total, m.example
            );
        }
        if self.missing.len() > examples {
            let _ = writeln!(out, "  ... {} more path(s)", self.missing.len() - examples);
        }
        out
    }
}
