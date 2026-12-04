//! A set of YARD pages read into the input the converter takes: every class and module page, and
//! the YARD version the pages were written by.

use super::dialect::RubyDialect;
use super::yard_page::YardPage;
use crate::base::html::{Page, Reader};
use crate::languages::ruby::dump::Input;
use anyhow::{Result, anyhow, bail};

/// The text of the YARD HTML pages to read.
pub(crate) struct Pages<'a> {
    texts: &'a [&'a str],
}

impl<'a> Pages<'a> {
    /// Wraps the pages' text.
    pub(crate) fn new(texts: &'a [&'a str]) -> Self {
        Self { texts }
    }

    /// Reads the class and module pages among the pages into one input, with the YARD version the
    /// first page that names one was written by.
    pub(crate) fn read(&self) -> Result<(Input, Option<String>)> {
        if self.texts.is_empty() {
            bail!("no YARD HTML pages given");
        }
        let reader = Reader {
            dialect: RubyDialect,
        };
        let mut objs = vec![];
        let mut version = None;
        for text in self.texts {
            let doc = Page::parse(text);
            if version.is_none() {
                version = YardPage::new(&doc).version()?;
            }
            objs.extend(reader.objects(&doc)?);
        }
        if objs.is_empty() {
            return Err(anyhow!(
                "no YARD class or module pages among the inputs (pass the directory yard doc wrote)"
            ));
        }
        let input = Input {
            format_version: Some("1".into()),
            yard_version: version.clone(),
            yard: objs,
            html: true,
        };
        Ok((input, version))
    }
}
