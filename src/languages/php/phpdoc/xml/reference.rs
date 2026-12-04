//! A general reference in the text of the document, such as `&amp;` or `&#65;`.

use anyhow::Result;
use quick_xml::events::BytesRef;

/// One reference as the XML reader reports it.
pub(crate) struct Reference<'a>(BytesRef<'a>);

impl<'a> Reference<'a> {
    pub(crate) fn new(reference: BytesRef<'a>) -> Self {
        Self(reference)
    }

    /// The text the reference stands for: a character reference, or one of the five predefined
    /// entities. An unknown entity name is kept as written.
    pub(crate) fn text(&self) -> Result<String> {
        Ok(match self.0.resolve_char_ref()? {
            Some(c) => c.to_string(),
            None => match self.0.decode()?.as_ref() {
                "lt" => "<".into(),
                "gt" => ">".into(),
                "amp" => "&".into(),
                "quot" => "\"".into(),
                "apos" => "'".into(),
                other => format!("&{other};"),
            },
        })
    }
}
