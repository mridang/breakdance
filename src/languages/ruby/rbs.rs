//! RBS signature text, as RDoc's Aliki theme and YARD show it. A method's text is its parameter
//! list in parentheses, an optional block, and the return type after the arrow; an attribute's text
//! is its bare type. Each parameter keeps its name when RBS gives one, with its type as written,
//! and only the first overload is read.

use super::types::Types;

/// The arrow RBS writes between a signature's parameters and its return type, in either spelling.
const ARROWS: [&str; 2] = ["->", "→"];

/// One parameter of an RBS signature: its name when it has one, and its type as written.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RbsParam {
    /// The name, or none for an unnamed positional parameter.
    pub(crate) name: Option<String>,
    /// The type as written, without its optional `?`, `*` or `**` mark.
    pub(crate) ty: String,
}

/// A parsed RBS signature: its parameters, and its return type when it has one.
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct RbsSignature {
    /// The parameters in position order.
    pub(crate) params: Vec<RbsParam>,
    /// The return type, or the type of an attribute.
    pub(crate) returns: Option<String>,
}

impl RbsSignature {
    /// The signature a text gives: a parenthesised parameter list, else a bare type that is the
    /// return type of an attribute. Text with no closed parameter list gives none.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        if !text.starts_with('(') {
            return Some(Self {
                params: vec![],
                returns: Some(text.to_string()),
            });
        }
        let close = Types::BRACKETS.matching_close(text, 0)?;
        let params = Types::split(&text[1..close], ',')
            .iter()
            .filter(|param| !param.is_empty())
            .map(|param| RbsParam::parse(param))
            .collect();
        let rest = text[close + 1..].trim_start();
        let rest = if rest.starts_with('{') {
            rest[Types::BRACKETS.matching_close(rest, 0)? + 1..].trim_start()
        } else {
            rest
        };
        let returns = ARROWS
            .iter()
            .find_map(|arrow| rest.strip_prefix(arrow))
            .map(|ret| ret.split(" | (").next().unwrap_or("").trim())
            .filter(|ret| !ret.is_empty())
            .map(String::from);
        Some(Self { params, returns })
    }
}

impl RbsParam {
    /// One parameter: `?` and the `*` or `**` marks are dropped, a keyword is `name: Type`, and a
    /// positional is `Type` or `Type name`, the name being the last word when it is one.
    fn parse(text: &str) -> Self {
        let text = text
            .trim()
            .trim_start_matches('?')
            .trim_start_matches("**")
            .trim_start_matches('*')
            .trim();
        if let Some((name, ty)) = text.split_once(':') {
            if Self::is_name(name.trim()) && !ty.starts_with(':') {
                return Self::named(name.trim(), ty.trim());
            }
        }
        match text.rsplit_once(' ') {
            Some((ty, name)) if Self::is_name(name) => Self::named(name, ty.trim()),
            _ => Self {
                name: None,
                ty: text.to_string(),
            },
        }
    }

    /// A parameter with its name and type.
    fn named(name: &str, ty: &str) -> Self {
        Self {
            name: Some(name.to_string()),
            ty: ty.to_string(),
        }
    }

    /// True for a lower-case identifier, the form a parameter name takes.
    fn is_name(text: &str) -> bool {
        text.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
            && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "rbs.test.rs"]
mod tests;
