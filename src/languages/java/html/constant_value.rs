//! A constant's declared type and value as `constant-values.html` writes them.

/// A constant as the constants page prints it: its type, and its value as written in the source.
pub(crate) struct ConstantValue {
    pub(crate) ty: String,
    pub(crate) raw: String,
}

impl ConstantValue {
    /// The constant as the JSON dump spells it (`String.valueOf`), undoing the source literal.
    pub(crate) fn literal(&self) -> String {
        let raw = self.raw.as_str();
        match self.ty.as_str() {
            "String" if raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"') => raw
                [1..raw.len() - 1]
                .replace("\\n", "\n")
                .replace("\\t", "\t")
                .replace("\\\"", "\"")
                .replace("\\\\", "\\"),
            "long" => raw.strip_suffix(['L', 'l']).unwrap_or(raw).to_string(),
            "float" => raw.strip_suffix(['f', 'F']).unwrap_or(raw).to_string(),
            "char" if raw.len() == 3 && raw.starts_with('\'') && raw.ends_with('\'') => {
                raw[1..2].to_string()
            }
            _ => raw.to_string(),
        }
    }
}
