//! The class page of phpDocumentor HTML (`classes/<Ns-Cls>.html`): the class article of one page,
//! with its labels and the constants, properties and methods the page lists.

use crate::base::html::{Node, Page};
use crate::languages::php::article::{Article, FoundIn, MemberKind, Summary};
use crate::languages::php::model::{Class, ClassConst, ClassKind, Literal, Method, Prop, Ty};
use anyhow::{Context, Result};

/// The articles of the page, each a class, a member or a file.
const ARTICLE: &str = "article";
/// The class page's root selectors.
const HEADER_LINK: &str = "a.headerlink";
/// The `found in` aside of the class itself.
const FOUND_IN: &str = "aside.phpdocumentor-element-found-in";
/// The docblock summary of the class itself.
const SUMMARY: &str = "p.phpdocumentor-summary";
/// The labels above the first member, and the member articles that end them.
const LABELS: &str = "article, div.phpdocumentor-label";

/// One class page: the page's root element, read for its class article and members.
pub(crate) struct ClassPage<'a> {
    /// The root element of the page.
    root: Node<'a>,
}

impl<'a> ClassPage<'a> {
    /// Wraps the root of a parsed page.
    pub(crate) fn new(page: &'a Page) -> Self {
        Self {
            root: Node(page.root()),
        }
    }

    /// Every article of the page, in document order.
    fn articles(&self) -> impl Iterator<Item = Article<'a>> {
        self.root.all(ARTICLE).into_iter().map(Article::new)
    }

    /// Whether the page has a class, interface, trait or enum article.
    pub(crate) fn has_article(&self) -> bool {
        self.articles().any(|a| a.class_kind().is_some())
    }

    /// The class article and its kind: the first article with a class-like token.
    fn class_article(&self) -> Option<(Article<'a>, ClassKind)> {
        self.articles().find_map(|a| a.class_kind().map(|k| (a, k)))
    }

    /// The FQCN from the class's own heading anchor (`a.headerlink` to `classes/Ns-Cls.html#...`).
    /// PHP identifiers never contain `-`, so the dashed form maps back to `Ns\Cls` without loss.
    fn name(&self) -> Option<String> {
        self.root.all(HEADER_LINK).iter().find_map(|a| {
            let href = a.attr("href")?;
            let rest = href.strip_prefix("classes/")?;
            let stem = rest.split('.').next()?;
            (!stem.is_empty()).then(|| stem.replace('-', "\\"))
        })
    }

    /// Reads the class and its constants, properties and methods.
    pub(crate) fn read(&self) -> Result<Class> {
        let name = self
            .name()
            .context("no classes/<Ns-Cls>.html heading anchor names the class")?;
        let (_, kind) = self
            .class_article()
            .context("no class article in the page")?;
        let labels = read_labels(self.root);
        let file = FoundIn::new(self.root.first(FOUND_IN)).file();
        let doc_comment = Summary::new(self.root.first(SUMMARY)).doc_comment();
        let members = self
            .articles()
            .filter_map(|article| member(article, kind))
            .collect::<Result<Vec<Member>>>()?;
        let sorted = sort_members(members);

        Ok(Class {
            name,
            kind,
            is_abstract: labels.is_abstract,
            is_final: labels.is_final,
            file,
            doc_comment,
            constants: sorted.constants,
            properties: sorted.properties,
            methods: sorted.methods,
        })
    }
}

/// The labels above the first member of a class page: `Abstract yes` and `Final yes`.
#[derive(Default)]
struct Labels {
    /// Whether the class is abstract.
    is_abstract: bool,
    /// Whether the class is final.
    is_final: bool,
}

/// Reads the labels of the page in document order, stopping at the first member article.
fn read_labels(root: Node<'_>) -> Labels {
    root.all(LABELS)
        .into_iter()
        .take_while(|node| {
            !(node.tag() == "article" && Article::new(*node).member_kind().is_some())
        })
        .fold(Labels::default(), |labels, node| {
            if node.tag() != "div" {
                return labels;
            }
            let flat: String = node
                .text()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
                .to_lowercase();
            Labels {
                is_abstract: labels.is_abstract || flat.contains("abstractyes"),
                is_final: labels.is_final || flat.contains("finalyes"),
            }
        })
}

/// One member of a class page, read into its typed value.
enum Member {
    /// A class constant.
    Constant(ClassConst),
    /// A property.
    Property(Prop),
    /// A method.
    Method(Method),
}

/// Reads one article of a class page as a member. An article that is not a member gives `None`.
fn member(article: Article<'_>, kind: ClassKind) -> Option<Result<Member>> {
    article.member_kind().map(|member_kind| match member_kind {
        MemberKind::Method => method(article, kind).map(Member::Method),
        MemberKind::Property => property(article).map(Member::Property),
        MemberKind::Constant => constant(article).map(Member::Constant),
    })
}

/// The members of a class page, grouped by kind, each in document order.
#[derive(Default)]
struct Sorted {
    /// The class constants.
    constants: Vec<ClassConst>,
    /// The properties.
    properties: Vec<Prop>,
    /// The methods.
    methods: Vec<Method>,
}

/// Groups the members by kind. Each group keeps the document order of its members.
fn sort_members(members: Vec<Member>) -> Sorted {
    members
        .into_iter()
        .fold(Sorted::default(), |sorted, member| match member {
            Member::Constant(c) => Sorted {
                constants: sorted.constants.into_iter().chain([c]).collect(),
                ..sorted
            },
            Member::Property(p) => Sorted {
                properties: sorted.properties.into_iter().chain([p]).collect(),
                ..sorted
            },
            Member::Method(m) => Sorted {
                methods: sorted.methods.into_iter().chain([m]).collect(),
                ..sorted
            },
        })
}

/// The member name. A member without a name is an error.
fn name(article: Article<'_>) -> Result<String> {
    article.name().context("member without a name")
}

/// Whether the member is deprecated: a `deprecated` token on its element or a `deprecated` label.
fn is_deprecated(article: Article<'_>) -> bool {
    article.token_deprecated() || article.labelled_deprecated()
}

/// The method, of a class of `kind`. An interface method is abstract, and a constructor has no
/// declared return type, because phpDocumentor prints `mixed` where none is declared.
fn method(article: Article<'_>, kind: ClassKind) -> Result<Method> {
    let name = name(article)?;
    let sig = article.signature();
    let return_type = if name == "__construct" {
        None
    } else {
        sig.response_type().and_then(|r| r.ty())
    };
    Ok(Method {
        visibility: article.visibility().into(),
        is_static: sig.has_word("static"),
        is_abstract: sig.has_word("abstract") || kind == ClassKind::Interface,
        is_final: sig.has_word("final"),
        return_type,
        parameters: sig.params(),
        doc_comment: article.summary().doc_comment(),
        deprecated: is_deprecated(article),
        line: article.found_in().line(),
        name,
    })
}

/// The property. Its type is not read: the page shows one type for a property, which is its native
/// type, its `@var` type or `mixed`, and the page does not say which.
fn property(article: Article<'_>) -> Result<Prop> {
    let sig = article.signature();
    let default = sig.default_value();
    Ok(Prop {
        name: name(article)?.trim_start_matches('$').to_string(),
        visibility: article.visibility().into(),
        is_static: sig.has_word("static"),
        readonly: sig.has_word("readonly"),
        has_default: default.is_some(),
        default: default
            .as_deref()
            .map_or(Literal::Null, Literal::from_source),
        doc_comment: article.summary().doc_comment(),
        deprecated: is_deprecated(article),
    })
}

/// The class constant, with its native type when the page shows one.
fn constant(article: Article<'_>) -> Result<ClassConst> {
    let name = name(article)?;
    let sig = article.signature();
    let ty: Option<Ty> = sig.type_text().and_then(|t| t.ty());
    Ok(ClassConst {
        name,
        visibility: article.visibility().into(),
        is_final: sig.has_word("final"),
        ty,
        value: Literal::from_source(&sig.default_value().unwrap_or_default()),
        doc_comment: article.summary().doc_comment(),
        deprecated: is_deprecated(article),
    })
}
