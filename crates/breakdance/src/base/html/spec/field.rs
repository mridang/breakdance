//! One named value a page or a member reads: a selector, how the matched element is read, and the
//! elements its text skips.

use super::read::Read;
use super::value::Value;
use crate::base::html::{Links, Node, parameter_parts};
use scraper::{ElementRef, Selector};

/// Which elements a field reads, relative to the scope element it is read from.
#[derive(Clone, Copy)]
enum Select {
    /// The descendants of the scope element that match the selector.
    Within(&'static str),
    /// The scope element itself.
    Itself,
    /// The element right after the scope element, when it matches the selector. A member's own
    /// docblock, or a `dd` after its `dt`, is read this way.
    Beside(&'static str),
    /// The elements that follow the scope element, as long as each one matches the selector. The
    /// blocks after a heading, up to the first element that is not one, are read this way.
    After(&'static str),
}

/// A field of a record. It selects one element, or every match when `many` is set, under the
/// element the record reads, and reads each matched element with its `Read`.
pub struct Field {
    /// The name the value is stored under.
    name: &'static str,
    /// Which elements the field reads.
    select: Select,
    /// How the matched element is read.
    read: Read,
    /// Selectors of elements dropped, with their text, from the text the field reads.
    skip: &'static [&'static str],
    /// Whether every match is read, giving a list, rather than only the first.
    many: bool,
    /// Whether the text read is split into its top-level comma-separated parts, as the fields of a
    /// tuple variant are, giving a list.
    split: bool,
    /// A selector whose matches hide the elements inside them: a selected element with an
    /// ancestor that matches it is not read. None reads every selected element.
    outside: Option<&'static str>,
}

impl Field {
    /// A field that reads the first element matching `select` under the scope element.
    pub const fn within(name: &'static str, select: &'static str, read: Read) -> Self {
        Self::of(name, Select::Within(select), read)
    }

    /// A field that reads the scope element itself.
    pub const fn itself(name: &'static str, read: Read) -> Self {
        Self::of(name, Select::Itself, read)
    }

    /// A field that reads the element right after the scope element, when it matches `select`.
    /// This is how a member's docblock is read from the element that follows its heading.
    pub const fn beside(name: &'static str, select: &'static str, read: Read) -> Self {
        Self::of(name, Select::Beside(select), read)
    }

    /// A field that reads the elements after the scope element, as long as each one matches
    /// `select`. Read once, it takes the first of them; with [`Field::many`], every one.
    pub const fn after(name: &'static str, select: &'static str, read: Read) -> Self {
        Self::of(name, Select::After(select), read)
    }

    /// A field with no skipped elements, read once and not split.
    const fn of(name: &'static str, select: Select, read: Read) -> Self {
        Self {
            name,
            select,
            read,
            skip: &[],
            many: false,
            split: false,
            outside: None,
        }
    }

    /// The same field, leaving out every selected element that sits inside an element `css`
    /// matches. A page's own comment is read this way, past the comments of its members.
    pub const fn outside(self, css: &'static str) -> Self {
        Self {
            outside: Some(css),
            ..self
        }
    }

    /// The same field, dropping the elements `skip` names from the text it reads.
    pub const fn skipping(self, skip: &'static [&'static str]) -> Self {
        Self { skip, ..self }
    }

    /// The same field, reading every match into a list rather than only the first.
    pub const fn many(self) -> Self {
        Self { many: true, ..self }
    }

    /// The same field, splitting the text it reads at its top-level commas into a list of parts,
    /// the way the fields of a tuple variant are split. Angle and round brackets nest, so a
    /// part such as `Map<K, V>` stays whole.
    pub const fn split(self) -> Self {
        Self {
            split: true,
            ..self
        }
    }

    /// The name the value is stored under.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The value this field reads from the scope element, or none when nothing it reads has a
    /// value. Existence fields always have one.
    pub fn value(&self, scope: Node<'_>, links: Option<&dyn Links>) -> Option<Value> {
        if matches!(self.read, Read::Exists) {
            return Some(Value::Flag(!self.targets(scope).is_empty()));
        }
        if self.many {
            let texts: Vec<String> = self
                .targets(scope)
                .into_iter()
                .flat_map(|node| self.read.all(node, self.skip, links))
                .flat_map(|text| self.parts(text))
                .collect();
            return Some(Value::List(texts));
        }
        let text = self
            .target(scope)
            .and_then(|node| self.read.of(node, self.skip, links))?;
        Some(if self.split {
            Value::List(parameter_parts(&text))
        } else {
            Value::Text(text)
        })
    }

    /// The pieces one read text becomes: its parts when the field splits, otherwise the text.
    fn parts(&self, text: String) -> Vec<String> {
        if self.split {
            parameter_parts(&text)
        } else {
            vec![text]
        }
    }

    /// Every element the field selects under the scope, in document order.
    fn targets<'a>(&self, scope: Node<'a>) -> Vec<Node<'a>> {
        match self.select {
            Select::Within(css) => scope
                .all(css)
                .into_iter()
                .filter(|node| self.outside.is_none_or(|out| !node.within(out)))
                .collect(),
            Select::Itself => vec![scope],
            Select::Beside(_) => self.target(scope).into_iter().collect(),
            Select::After(css) => {
                let selector = Selector::parse(css).expect("static selector");
                scope
                    .next_siblings()
                    .into_iter()
                    .take_while(|next| selector.matches(&next.0))
                    .collect()
            }
        }
    }

    /// The first element the field selects under the scope.
    fn target<'a>(&self, scope: Node<'a>) -> Option<Node<'a>> {
        match self.select {
            Select::Within(css) if self.outside.is_none() => scope.first(css),
            Select::Within(_) => self.targets(scope).into_iter().next(),
            Select::Itself => Some(scope),
            Select::Beside(css) => {
                let selector = Selector::parse(css).expect("static selector");
                scope
                    .0
                    .next_siblings()
                    .find_map(ElementRef::wrap)
                    .filter(|next| selector.matches(next))
                    .map(Node)
            }
            Select::After(_) => self.targets(scope).into_iter().next(),
        }
    }
}

#[cfg(test)]
#[path = "field.test.rs"]
mod tests;
