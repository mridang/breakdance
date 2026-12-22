//! One `dart doc` page. The page spec names every element the reader takes: the package name,
//! the breadcrumb, the description and every link of the whole page, and under the main content
//! the heading, the description paragraphs, the badges and type parameters of the heading, the
//! summary rows with their signatures, parameters and types, and the supertype lists. `DartPage`,
//! `Row`, `Param` and `TypeText` are views that give those values their Dart meaning.

use crate::base::html::blob_location;
use crate::base::html::spec::{Field, Member, PageSpec, PageValues, Read, Record, Section};
use crate::base::html::{Brackets, Node, Page, collapse_whitespace};
use crate::model::Location;
use scraper::ElementRef;

/// The text of a type as written.
const TEXT: Field = Field::itself("text", Read::Text);

/// The targets of the links a type holds.
const LINKS: Field = Field::within("links", "a", Read::Attr("href")).many();

/// The names a type writes outside its links.
const NAMES: Field = Field::itself("names", Read::Each(TypeText::names)).many();

/// A type: its text, its links and its unlinked names.
const TYPE: Record = Record::new(&[TEXT, LINKS, NAMES]);

/// A signature of a summary row, read as a type, with its return type, parameters and type
/// parameters nested. A signature inside a type is not one of the row's own.
const SIGNATURE: Section = Section::new(
    ".signature",
    "signature",
    Record::new(&[
        TEXT,
        LINKS,
        NAMES,
        Field::within("parametered", ".parameter", Read::Exists),
    ]),
)
.nested(&[
    Section::new(".returntype", "returns", TYPE),
    Section::new(
        ".parameter",
        "param",
        Record::new(&[
            Field::within("name", ".parameter-name", Read::Text),
            Field::itself("text", Read::Text),
            Field::within("default", ".default-value", Read::Text),
            Field::itself("group", Read::With(Param::group)),
        ]),
    )
    .requiring("name")
    .nested(&[Section::new(".type-annotation", "type", TYPE)]),
    Section::new(".type-parameter", "tparam", Record::new(&[TEXT])),
]);

/// A summary row: the term that names a member, read with the description that follows it.
const ROW: Section = Section::new(
    "dt",
    "row",
    Record::new(&[
        Field::itself("id", Read::Attr("id")),
        Field::within("name", ".name", Read::Text),
        Field::itself("borrowed", Read::With(Row::borrowed)),
        Field::itself("deprecated", Read::With(Row::deprecated)),
        Field::itself("features", Read::Each(Row::badges)).many(),
        Field::itself("summary", Read::With(Row::summary)),
        Field::itself("call", Read::With(Row::shown_call)),
    ]),
)
.requiring("name")
.nested(&[SIGNATURE]);

/// The main content of every page.
const MAIN: &str = "#dartdoc-main-content";

/// The page: what the whole page names, the heading and description of its main content, its
/// summary sections and its supertype lists.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("package", ".package-name", Read::Text),
        Field::within("crumb", ".self-crumb", Read::Text),
        Field::within("desc", "meta[name=description]", Read::Attr("content")),
        Field::within("tparams", "h1 .type-parameter", Read::With(DartPage::word)).many(),
        Field::within("sidebar", MAIN, Read::Attr("data-below-sidebar")),
        Field::within("kind", MAIN, Read::With(DartPage::heading_kind)),
        Field::within("name", MAIN, Read::With(DartPage::heading_name)),
        Field::within("word", MAIN, Read::With(DartPage::heading_word)),
        Field::within("source", "#dartdoc-main-content pre", Read::Raw),
        Field::within(
            "link",
            "#dartdoc-main-content a.source-link",
            Read::Attr("href"),
        ),
        Field::within(
            "docs",
            "#dartdoc-main-content section.desc p, #dartdoc-main-content section.desc pre",
            Read::With(DartPage::paragraph),
        )
        .many(),
        Field::within("features", "#dartdoc-main-content h1 a.feature", Read::Text).many(),
        Field::within(
            "type_params",
            "#dartdoc-main-content h1 .type-parameter",
            Read::With(DartPage::outer),
        )
        .many(),
    ]),
    &[
        Section::new(
            "#dartdoc-main-content section.summary[id]",
            "summary",
            Record::new(&[Field::itself("id", Read::Attr("id"))]),
        )
        .nested(&[ROW]),
        Section::new(
            "#dartdoc-main-content dd",
            "supers",
            Record::new(&[Field::itself("label", Read::With(DartPage::label))]),
        )
        .requiring("label")
        .nested(&[Section::new("li", "item", TYPE)]),
    ],
);

/// What a page documents.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum PageKind {
    /// A library, with its top-level members.
    Library,
    /// A class, mixin, enum, extension or extension type, by the word that names it.
    Declaration(&'static str),
    /// One member's own page, which shows its declared source.
    Member,
    /// A typedef page, which the library page already gives, or a page of no known kind.
    Other,
}

/// One page as read.
pub(crate) struct DartPage {
    /// The values the page spec read.
    values: PageValues,
}

impl DartPage {
    /// The kinds of a declaration's page, as its file name writes them, in the order its heading's
    /// words are tried.
    const KINDS: &'static str = "extension-type extension enum typedef class mixin";

    /// Reads one page.
    pub(crate) fn read(text: &str) -> Self {
        let html = Page::parse(text);
        let values = PAGE.read(Node(html.root()));
        Self {
            values: values.expect("a spec that requires nothing reads every page"),
        }
    }

    /// The text of one of the page's own fields.
    fn own(&self, field: &str) -> Option<&str> {
        self.values.own.text(field)
    }

    /// The `span` that names the object in the heading of the main content.
    fn heading(main: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
        let h1 = main.first("h1")?;
        Some((h1, h1.first("span")?))
    }

    /// The kind the heading's span names by its `kind-*` class.
    fn heading_kind(main: Node<'_>) -> Option<String> {
        let (_, span) = Self::heading(main)?;
        let kind = span
            .0
            .value()
            .classes()
            .find_map(|c| c.strip_prefix("kind-"));
        kind.map(String::from)
    }

    /// The name the heading's span gives, without its type arguments and bounds.
    fn heading_name(main: Node<'_>) -> Option<String> {
        let (_, span) = Self::heading(main)?;
        let text = span.raw_text();
        let (kept, _) = text
            .chars()
            .fold((String::new(), 0usize), |(kept, depth), c| match c {
                '<' => (kept, depth + 1),
                '>' => (kept, depth.saturating_sub(1)),
                _ if depth == 0 => (kept + &c.to_string(), depth),
                _ => (kept, depth),
            });
        Some(collapse_whitespace(&kept))
    }

    /// The heading's text after the name, such as `extension type`, with whitespace collapsed.
    fn heading_word(main: Node<'_>) -> Option<String> {
        let (h1, span) = Self::heading(main)?;
        let text = h1.raw_text();
        let after = text.split_once(span.raw_text().as_str()).map(|(_, a)| a);
        Some(collapse_whitespace(after.unwrap_or("")))
    }

    /// The first word of an element's text.
    fn word(node: Node<'_>) -> Option<String> {
        node.text().split_whitespace().next().map(String::from)
    }

    /// A description paragraph as written, trimmed.
    fn paragraph(node: Node<'_>) -> Option<String> {
        Some(node.raw_text().trim().to_string())
    }

    /// A type parameter's text, unless it is nested in another's bound.
    fn outer(node: Node<'_>) -> Option<String> {
        (!node.within(".type-parameter")).then(|| node.text())
    }

    /// The label of the term before a description, when that term has no id.
    fn label(dd: Node<'_>) -> Option<String> {
        let before = dd.0.prev_siblings().filter_map(ElementRef::wrap).map(Node);
        let dt = before
            .take_while(|n| n.tag() != "dd")
            .find(|n| n.tag() == "dt")?;
        dt.attr("id").is_none().then(|| dt.text())
    }

    /// The package name the page gives.
    pub(crate) fn package(&self) -> Option<&str> {
        self.own("package")
    }

    /// The directory of the page's library, from the sidebar its main content names.
    pub(crate) fn dir(&self) -> &str {
        let sidebar = self.own("sidebar").unwrap_or("");
        sidebar.split('/').next().unwrap_or("")
    }

    /// The name the heading gives.
    pub(crate) fn name(&self) -> &str {
        self.own("name").unwrap_or("")
    }

    /// The words the heading gives after the name, such as `abstract method`.
    pub(crate) fn heading_words(&self) -> &str {
        self.own("word").unwrap_or("")
    }

    /// What the page documents, from its heading's kind and the words after its name.
    pub(crate) fn kind(&self) -> PageKind {
        let Some(kind) = self.own("kind") else {
            return PageKind::Other;
        };
        let word = self.own("word").unwrap_or("");
        let named = Self::KINDS.split_whitespace();
        let named = named
            .into_iter()
            .find(|k| word.contains(&k.replace('-', " ")));
        match Self::KINDS.split_whitespace().find(|k| *k == kind) {
            _ if kind == "library" => PageKind::Library,
            None => PageKind::Member,
            Some(kind) => match named.unwrap_or(kind) {
                "typedef" => PageKind::Other,
                kind => PageKind::Declaration(kind),
            },
        }
    }

    /// True for a kind a declaration's page is.
    pub(crate) fn declares(kind: &str) -> bool {
        Self::KINDS.split_whitespace().any(|k| k == kind)
    }

    /// The library the description names, else the page's directory.
    pub(crate) fn library(&self) -> &str {
        let desc = self.own("desc").unwrap_or("");
        let rest = desc.split(" from the ").nth(1);
        rest.and_then(|r| r.split(" library").next())
            .unwrap_or(self.dir())
    }

    /// The entry file the breadcrumb names, when it names a Dart file.
    pub(crate) fn entry_file(&self) -> Option<&str> {
        self.own("crumb").filter(|c| c.ends_with(".dart"))
    }

    /// The first word of every type parameter a heading of the page declares.
    pub(crate) fn type_parameter_names(&self) -> &[String] {
        self.values.own.list("tparams")
    }

    /// The description paragraphs joined by blank lines, as `///` lines.
    pub(crate) fn docs(&self) -> Option<String> {
        let docs = self.values.own.list("docs");
        (!docs.is_empty()).then(|| Row::commented(&docs.join("\n\n")))
    }

    /// The badges of the heading, such as `abstract` or `sealed`.
    pub(crate) fn features(&self) -> &[String] {
        self.values.own.list("features")
    }

    /// The type parameters the heading declares, each as its name and bound.
    pub(crate) fn type_params(&self) -> Vec<(&str, Option<&str>)> {
        let params = self.values.own.list("type_params").iter();
        params.map(|t| Row::type_param(t)).collect()
    }

    /// The types of each supertype list under `label`, in order.
    pub(crate) fn supers(&self, label: &str) -> Vec<Vec<TypeText<'_>>> {
        let lists = self.values.of_kind("supers").into_iter();
        let same = |text: &str| text.replace('-', " ") == label.replace('-', " ");
        let lists = lists.filter(|list| list.values.text("label").is_some_and(same));
        let types = lists.map(|list| list.children.iter().map(TypeText).collect());
        types.collect()
    }

    /// The rows of every summary section, in order, each with its section's id.
    pub(crate) fn rows(&self) -> Vec<Row<'_>> {
        let sections = self.values.of_kind("summary").into_iter();
        let rows = sections.flat_map(|summary| {
            let section = summary.values.text("id").unwrap_or("");
            summary
                .children
                .iter()
                .map(move |member| Row { section, member })
        });
        rows.collect()
    }

    /// The owner a member's page names: its class, else its library.
    pub(crate) fn owner(&self) -> &str {
        let desc = self.own("desc").unwrap_or("");
        let rest = desc.split(" from Class ").nth(1);
        let rest = rest.or_else(|| desc.split(" from the ").nth(1));
        rest.and_then(|r| r.split_whitespace().next())
            .unwrap_or_else(|| self.library())
    }

    /// The name of the member a member's page documents, without its owner.
    pub(crate) fn member_name(&self) -> &str {
        let name = self.name();
        name.strip_prefix("operator ")
            .unwrap_or_else(|| name.rsplit('.').next().unwrap_or(""))
    }

    /// The source a member's page shows: its first code block, as written.
    pub(crate) fn source(&self) -> &str {
        self.own("source").unwrap_or("")
    }

    /// Where the page's "View source code" link points: the path of a blob link, else the file
    /// from the package's first `lib` directory on, and the first number its fragment holds, if any. Dartdoc writes the
    /// link only when the package configures `linkToSource`, from a template such as
    /// `https://host/o/r/blob/v1/%f%#L%l%`.
    pub(crate) fn location(&self) -> Option<Location> {
        let link = self.own("link")?;
        let linked = blob_location(link).filter(|found| found.file.ends_with(".dart"));
        if linked.is_some() {
            return linked;
        }
        let (path, fragment) = link.split_once('#').unwrap_or((link, ""));
        let path = path.split('?').next().unwrap_or(path);
        let segments: Vec<&str> = path.split('/').collect();
        let lib = segments.iter().position(|s| *s == "lib")?;
        let file = segments[lib..].join("/");
        let numbers = fragment.split(|c: char| !c.is_ascii_digit());
        let line = numbers
            .filter_map(|n| n.parse::<u32>().ok())
            .find(|line| *line > 0);
        file.ends_with(".dart").then_some(Location {
            linked: false,
            file,
            line,
        })
    }
}

/// A summary row of a page: the term that names a member, in the section that lists it.
#[derive(Clone, Copy)]
pub(crate) struct Row<'a> {
    /// The id of the section, such as `instance-methods`.
    pub(crate) section: &'a str,
    /// The row's values, with its signatures nested.
    member: &'a Member,
}

impl<'a> Row<'a> {
    /// The first description that follows a term.
    fn dd(dt: Node<'_>) -> Option<Node<'_>> {
        dt.next_siblings().into_iter().find(|n| n.tag() == "dd")
    }

    /// Set when the row is inherited, or an extension provides it.
    fn borrowed(dt: Node<'_>) -> Option<String> {
        let dd = Self::dd(dt);
        let from = |d: Node<'_>| d.has_class("inherited") || d.has(".from-extension");
        (dt.has_class("inherited") || dd.is_some_and(from)).then(String::new)
    }

    /// Set when the term or its name is marked deprecated.
    fn deprecated(dt: Node<'_>) -> Option<String> {
        (dt.has_class("deprecated") || dt.has(".deprecated")).then(String::new)
    }

    /// The badges of the term and its description: each `.feature`, or the text of a `.features`
    /// block that has none, as `factory` is written.
    fn badges(dt: Node<'_>) -> Vec<String> {
        let blocks = [Some(dt), Self::dd(dt)].into_iter().flatten();
        let blocks = blocks.flat_map(|n| n.all(".features"));
        blocks
            .flat_map(|block| match block.all(".feature") {
                spans if spans.is_empty() => vec![block.text()],
                spans => spans.iter().map(|f| f.text()).collect(),
            })
            .collect()
    }

    /// The description's text without its badges, its "available on" line and the signature an
    /// enum value shows.
    fn summary(dt: Node<'_>) -> Option<String> {
        let dd = Self::dd(dt)?;
        let kept =
            dd.0.children()
                .filter_map(|child| match ElementRef::wrap(child) {
                    None => child.value().as_text().map(|t| t.to_string()),
                    Some(el) => {
                        let n = Node(el);
                        let shown = !(n.has_class("features") || n.has_class("from-extension"));
                        (shown && !n.has(".signature")).then(|| n.raw_text())
                    }
                });
        let text = collapse_whitespace(&kept.collect::<String>());
        (!text.is_empty()).then_some(text)
    }

    /// The constructor call an enum value's description shows, such as `const Level(1)`, as the
    /// text after `const`: `Level(1)`. None when the description shows no such call.
    fn shown_call(dt: Node<'_>) -> Option<String> {
        let shown = Self::dd(dt)?.first(".signature")?.text();
        let call = collapse_whitespace(&shown);
        call.strip_prefix("const ")
            .map(|call| call.trim().to_string())
    }

    /// Each line of a text as a `///` comment line, without trailing spaces.
    pub(crate) fn commented(text: &str) -> String {
        let lines = text
            .lines()
            .map(|l| format!("/// {l}").trim_end().to_string());
        lines.collect::<Vec<_>>().join("\n")
    }

    /// A type parameter's text as its name and the bound it extends.
    fn type_param(text: &str) -> (&str, Option<&str>) {
        match text.split_once(" extends ") {
            Some((name, bound)) => (name, Some(bound)),
            None => (text, None),
        }
    }

    /// The id of the term, which names a constructor by its full name.
    pub(crate) fn id(&self) -> &'a str {
        self.member.values.text("id").unwrap_or("")
    }

    /// The name the term shows.
    pub(crate) fn shown(&self) -> &'a str {
        self.member.values.text("name").unwrap_or("")
    }

    /// True for a row another declaration owns: an inherited one, or one an extension provides.
    pub(crate) fn borrowed_row(&self) -> bool {
        self.member.values.get("borrowed").is_some()
    }

    /// True when the row has the badge.
    pub(crate) fn has(&self, feature: &str) -> bool {
        self.features().iter().any(|f| f == feature)
    }

    /// The badges of the row.
    pub(crate) fn features(&self) -> &'a [String] {
        self.member.values.list("features")
    }

    /// True when the term is marked deprecated or the row has the badge.
    pub(crate) fn is_deprecated(&self) -> bool {
        self.member.values.get("deprecated").is_some() || self.has("deprecated")
    }

    /// The description's text as `///` lines.
    pub(crate) fn docs(&self) -> Option<String> {
        self.member.values.text("summary").map(Self::commented)
    }

    /// The constructor call the row's description shows, as `shown_call` reads it.
    pub(crate) fn call(&self) -> Option<&'a str> {
        self.member.values.text("call")
    }

    /// The row's own signatures, in order.
    fn signatures(&self) -> Vec<&'a Member> {
        self.member.children_of("signature")
    }

    /// The member's signature: the first that lists parameters, else the last one.
    pub(crate) fn signature(&self) -> Option<TypeText<'a>> {
        let all = self.signatures();
        let listing = all.iter().find(|s| {
            s.values.text("text").is_some_and(|t| t.starts_with('('))
                || s.values.flag("parametered")
        });
        listing.or(all.last()).map(|s| TypeText(s))
    }

    /// The first signature, which a typedef row writes its aliased type in.
    pub(crate) fn first_signature(&self) -> Option<TypeText<'a>> {
        self.signatures().first().map(|s| TypeText(s))
    }

    /// The return type the signatures show.
    pub(crate) fn returns(&self) -> Option<TypeText<'a>> {
        let all = self.signatures().into_iter();
        all.flat_map(|s| s.children_of("returns"))
            .next()
            .map(TypeText)
    }

    /// The parameters the member's signature lists.
    pub(crate) fn params(&self) -> Vec<Param<'a>> {
        let params = self.signature().map(|s| s.0.children_of("param"));
        params.unwrap_or_default().into_iter().map(Param).collect()
    }

    /// The type parameters of the generic signature (`<R extends Object>`), when there is one.
    pub(crate) fn type_params(&self) -> Vec<(&'a str, Option<&'a str>)> {
        let generic = |s: &&Member| TypeText(s).written().starts_with('<');
        let generic = self.signatures().into_iter().find(generic);
        let params = generic.map(|g| g.children_of("tparam")).unwrap_or_default();
        let written = params.into_iter().map(|p| TypeText(p).written());
        written.map(Self::type_param).collect()
    }
}

/// A parameter a signature lists.
#[derive(Clone, Copy)]
pub(crate) struct Param<'a>(&'a Member);

impl<'a> Param<'a> {
    /// Round brackets only, as the parameter list of a function type is scanned.
    const PARENS: Brackets = Brackets {
        pairs: &[('(', ')')],
        quotes: &[],
        arrows: &[],
    };

    /// The groups open before the parameter: `{` for the named group, `[` for the optional one.
    /// Dartdoc writes the braces as text between the parameters; braces inside a type or a return
    /// type belong to a function type.
    fn group(p: Node<'_>) -> Option<String> {
        let sig = p
            .ancestors()
            .into_iter()
            .find(|a| a.has_class("signature"))?;
        let typed = |el: ElementRef<'_>| {
            let classes = el.value().classes();
            classes
                .into_iter()
                .any(|c| c == "returntype" || c == "type-annotation")
        };
        let before = sig.0.descendants().take_while(|n| n.id() != p.0.id());
        let texts = before.filter(|n| !n.ancestors().filter_map(ElementRef::wrap).any(typed));
        let texts = texts.filter_map(|n| n.value().as_text().map(|t| t.to_string()));
        let (named, optional) = texts.fold((false, false), |(named, optional), t| {
            let open = |was: bool, o: char, c: char| (was || t.contains(o)) && !t.contains(c);
            (open(named, '{', '}'), open(optional, '[', ']'))
        });
        let groups = [(named, '{'), (optional, '[')].into_iter();
        Some(groups.filter(|g| g.0).map(|g| g.1).collect())
    }

    /// The parameter's name.
    pub(crate) fn name(&self) -> &'a str {
        self.0.values.text("name").unwrap_or("")
    }

    /// True for a parameter in the named group.
    pub(crate) fn named(&self) -> bool {
        self.0.values.text("group").is_some_and(|g| g.contains('{'))
    }

    /// True for a parameter that may be left out: a named one not marked `required`, or one in
    /// the optional positional group.
    pub(crate) fn optional(&self) -> bool {
        let text = self.0.values.text("text").unwrap_or("");
        let group = self.0.values.text("group").unwrap_or("");
        (self.named() && !text.starts_with("required ")) || (!self.named() && group.contains('['))
    }

    /// The parameter's type.
    pub(crate) fn ty(&self) -> Option<TypeText<'a>> {
        self.0.children_of("type").into_iter().next().map(TypeText)
    }

    /// The parameter's type as the whole parameter writes it. dartdoc writes a parameter of a
    /// function type in the old form, with the return type as the type and the parameter list
    /// after the name (`int cb()`), so the type is that return type followed by `Function` and
    /// the list (`int Function()`), the form every other function type is written in.
    pub(crate) fn written_type(&self) -> Option<String> {
        let ty = collapse_whitespace(self.ty()?.text());
        let text = collapse_whitespace(self.0.values.text("text").unwrap_or(""));
        let marker = format!("{ty} {}", self.name());
        let after = text.find(&marker).map(|at| &text[at + marker.len()..]);
        let list = after.filter(|rest| rest.starts_with('('));
        let close = list.and_then(|rest| Self::PARENS.matching_close(rest, 0));
        match (list, close) {
            (Some(rest), Some(close)) => {
                let nullable = rest[close + 1..].starts_with('?');
                let end = close + 1 + usize::from(nullable);
                Some(format!("{ty} Function{}", &rest[..end]))
            }
            _ => Some(ty),
        }
    }

    /// The default value, without its `=`.
    pub(crate) fn default(&self) -> Option<String> {
        let shown = self.0.values.text("default").map(String::from);
        let written = || {
            let text = self.0.values.text("text")?;
            text.split_once(" = ").map(|(_, d)| d.to_string())
        };
        let default = shown.or_else(written)?;
        Some(default.trim_start_matches('=').trim().to_string())
    }
}

/// A type as a page writes it: its text, the targets of its links, and the names outside them.
#[derive(Clone, Copy)]
pub(crate) struct TypeText<'a>(&'a Member);

impl<'a> TypeText<'a> {
    /// The arrows a property's type may start with, which the type does not include.
    const ARROWS: [char; 3] = ['\u{2190}', '\u{2192}', '\u{2194}'];

    /// The identifiers of the text an element holds outside links and parameter names.
    fn names(node: Node<'_>) -> Vec<String> {
        let hidden = |el: ElementRef<'_>| {
            let named = el.value().classes().any(|c| c.contains("parameter-name"));
            named || el.value().name() == "a"
        };
        let texts = node.0.descendants();
        let texts = texts.filter(|n| !n.ancestors().filter_map(ElementRef::wrap).any(hidden));
        let texts = texts.filter_map(|n| n.value().as_text().map(|t| t.to_string()));
        let words = texts.collect::<Vec<_>>().join(" ");
        let words = words.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'));
        let words = words.filter(|w| !w.is_empty() && !w.starts_with(|c: char| c.is_ascii_digit()));
        words.map(String::from).collect()
    }

    /// The text as written.
    pub(crate) fn written(&self) -> &'a str {
        self.0.values.text("text").unwrap_or("")
    }

    /// The type's text, without a leading arrow.
    pub(crate) fn text(&self) -> &'a str {
        self.written().trim_start_matches(Self::ARROWS).trim()
    }

    /// The targets of the type's links.
    pub(crate) fn links(&self) -> &'a [String] {
        self.0.values.list("links")
    }

    /// The names the type writes outside its links.
    pub(crate) fn unlinked(&self) -> &'a [String] {
        self.0.values.list("names")
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
