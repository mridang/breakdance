//! What a declaration's own section says: its deprecation, description, notes and default value.

/// The docs of one declaration, as the rendered page states them.
#[derive(Default)]
pub(crate) struct Docs {
    pub(crate) deprecated: bool,
    pub(crate) message: Option<String>,
    pub(crate) text: Option<String>,
    pub(crate) notes: Vec<String>,
    pub(crate) default: Option<String>,
}

impl Docs {
    /// The docs as the raw comment would show them, for the rules that read tags.
    pub(crate) fn comment(&self) -> Option<String> {
        let mut lines = Vec::new();
        if let Some(t) = &self.text {
            lines.push(t.clone());
        }
        if let Some(m) = &self.message {
            lines.push(if m.is_empty() {
                "@deprecated".to_string()
            } else {
                format!("@deprecated {m}")
            });
        }
        lines.extend(self.notes.iter().cloned());
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}
