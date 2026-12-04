//! The heading of a dartdoc page: the `h1` of its main content and the span that names the object.

use super::node::Node;

/// The heading of the main content: the `h1`, and the `span` that holds the object's name.
pub(crate) struct Heading<'a> {
    h1: Node<'a>,
    span: Node<'a>,
}

impl<'a> Heading<'a> {
    const H1: &'static str = "h1";
    const SPAN: &'static str = "span";

    /// The heading of the main content, when it has an `h1` with a span.
    pub(crate) fn read(main: Node<'a>) -> Option<Self> {
        let h1 = main.first(Self::H1)?;
        let span = h1.first(Self::SPAN)?;
        Some(Self { h1, span })
    }

    /// The kind the span names, from its `kind-*` class.
    pub(crate) fn kind(&self) -> Option<&'a str> {
        self.span
            .attr("class")?
            .split_whitespace()
            .find_map(|c| c.strip_prefix("kind-"))
    }

    /// The name of the object, with its type arguments and bounds dropped.
    pub(crate) fn name(&self) -> String {
        strip_generics(&self.span.text())
    }

    /// The heading text after the name: a declaration's word (`class`, `mixin`, ...).
    pub(crate) fn after_name(&self) -> String {
        let span = self.span.text();
        self.h1
            .text()
            .split_once(span.as_str())
            .map(|(_, after)| after.to_string())
            .unwrap_or_default()
    }
}

/// Drops `<...>` (type arguments and bounds) from a heading, and collapses the whitespace left.
fn strip_generics(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for c in s.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
