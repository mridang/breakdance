//! The `code.phpdocumentor-signature` block of a declaration, and the text readers it needs: the
//! words before the name, the parameters, the types and the default value. The type text of a
//! fragment is read by `TypeText`.

use crate::languages::php::model::{Parameter, Ty};
use crate::languages::php::node::Element;
use scraper::{ElementRef, Node};

/// The signature block of one declaration. A declaration may have none.
pub(crate) struct Signature<'a>(Option<Element<'a>>);

impl<'a> Signature<'a> {
    /// The name element of the signature.
    const NAME: &'static str = ".phpdocumentor-signature__name";
    /// The return type of a callable.
    const RESPONSE_TYPE: &'static str = ".phpdocumentor-signature__response_type";
    /// The type of a property or constant.
    const TYPE: &'static str = ".phpdocumentor-signature__type";
    /// The default value of a property or constant.
    const DEFAULT_VALUE: &'static str = ".phpdocumentor-signature__default-value";
    /// One argument of a callable.
    const ARGUMENT: &'static str = ".phpdocumentor-signature__argument";
    /// The name of an argument.
    const ARGUMENT_NAME: &'static str = ".phpdocumentor-signature__argument__name";
    /// The type of an argument.
    const ARGUMENT_TYPE: &'static str = ".phpdocumentor-signature__argument__type";

    /// Wraps the signature element, when the declaration has one.
    pub(crate) fn new(element: Option<Element<'a>>) -> Self {
        Self(element)
    }

    /// The name element of the signature.
    fn name_element(&self) -> Option<Element<'a>> {
        self.0.as_ref()?.first(Self::NAME)
    }

    /// The name of the declaration as the signature shows it.
    pub(crate) fn name(&self) -> Option<String> {
        self.name_element().map(|n| n.text())
    }

    /// The words of the signature before its name, such as `public static`. The text before the
    /// name element is used, so a name that also occurs in the flag words (a method `a` in
    /// `public static a()`) cannot cut the flags short. Without a name element, all text counts.
    pub(crate) fn words(&self) -> Vec<String> {
        let Some(sig) = self.0.as_ref() else {
            return vec![];
        };
        let name_id = self.name_element().map(|n| n.node().id());
        let head: String = sig
            .node()
            .descendants()
            .take_while(|node| name_id != Some(node.id()))
            .filter_map(|node| node.value().as_text())
            .map(|text| &**text)
            .collect();
        head.split_whitespace().map(str::to_string).collect()
    }

    /// Whether one of the words before the name is `word`.
    pub(crate) fn has_word(&self, word: &str) -> bool {
        self.words().iter().any(|w| w == word)
    }

    /// The parameters of the signature, in declaration order. A signature without arguments has
    /// none.
    pub(crate) fn params(&self) -> Vec<Parameter> {
        let Some(signature) = self.0 else {
            return vec![];
        };
        signature
            .all(Self::ARGUMENT)
            .into_iter()
            .enumerate()
            .map(|(i, arg)| parameter(arg, i as u64))
            .collect()
    }

    /// The response type (the return type) the signature shows.
    pub(crate) fn response_type(&self) -> Option<TypeText<'a>> {
        self.type_at(Self::RESPONSE_TYPE)
    }

    /// The property or constant type the signature shows.
    pub(crate) fn type_text(&self) -> Option<TypeText<'a>> {
        self.type_at(Self::TYPE)
    }

    /// The default value of a property or constant, as the page shows it, when there is one.
    pub(crate) fn default_value(&self) -> Option<String> {
        self.0
            .as_ref()?
            .first(Self::DEFAULT_VALUE)
            .map(|d| d.text())
    }

    /// The type fragment at the given selector, when the signature has one.
    fn type_at(&self, css: &str) -> Option<TypeText<'a>> {
        self.0.as_ref()?.first(css).map(TypeText::new)
    }
}

/// One argument element of a signature, read into a typed parameter. A parameter is optional when
/// its text has a `[`, or when it has a default; variadic when it has `...`; by reference when it
/// has `&`. The default is the text after the first `=`, without a closing `]`.
fn parameter(arg: Element<'_>, position: u64) -> Parameter {
    let full = arg.text();
    let name = arg
        .first(Signature::ARGUMENT_NAME)
        .map(|n| n.text())
        .unwrap_or_default()
        .trim_start_matches('$')
        .to_string();
    let ty = arg
        .first(Signature::ARGUMENT_TYPE)
        .and_then(|t| TypeText::new(t).ty());
    let default = arg
        .raw_text()
        .split_once('=')
        .map(|(_, d)| d.trim().trim_end_matches(']').trim().to_string())
        .filter(|d| !d.is_empty());
    Parameter {
        name,
        position: Some(position),
        ty,
        optional: full.contains('[') || default.is_some(),
        variadic: full.contains("..."),
        by_ref: full.contains('&'),
        default,
    }
}

/// One type fragment of a signature, such as a response type or an argument type.
pub(crate) struct TypeText<'a>(Element<'a>);

impl<'a> TypeText<'a> {
    /// Wraps the fragment element.
    pub(crate) fn new(element: Element<'a>) -> Self {
        Self(element)
    }

    /// The text of the fragment, normalised. An `<abbr title="\Ns\C">` gives the FQCN, not its
    /// label, and a nested element is read the same way.
    pub(crate) fn text(&self) -> String {
        let raw: String = self
            .0
            .node()
            .children()
            .map(|child| match child.value() {
                Node::Text(t) => String::from(&**t),
                Node::Element(el) if el.name() == "abbr" && el.attr("title").is_some() => {
                    el.attr("title").unwrap_or_default().to_string()
                }
                Node::Element(_) => ElementRef::wrap(child)
                    .map(|inner| TypeText::new(Element::new(inner)).text())
                    .unwrap_or_default(),
                _ => String::new(),
            })
            .collect();
        normalize(&raw)
    }

    /// The native type of the fragment, with its nullable flag; `None` when the text is empty.
    pub(crate) fn ty(&self) -> Option<Ty> {
        Ty::from_text(&self.text())
    }
}

/// `? \Ns\A | null` becomes `?Ns\A|null`: whitespace (including NBSP) dropped, leading `\` removed
/// from each member.
fn normalize(raw: &str) -> String {
    let compact: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    let (nullable, rest) = match compact.strip_prefix('?') {
        Some(rest) => ("?", rest),
        None => ("", compact.as_str()),
    };
    let members: Vec<&str> = rest
        .split('|')
        .map(|p| p.trim_start_matches('\\'))
        .collect();
    format!("{nullable}{}", members.join("|"))
}
