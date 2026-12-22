//! One DocC render JSON document, as the archive keeps it under `data/documentation`. The identifier
//! gives the page's URL, the metadata its heading, title, platforms and requirement, and the
//! hierarchy its ancestors. The first Swift declaration gives the tokens, the content gives the
//! prose, and the relationship sections give the conformances and inheritances. Identifiers resolve
//! through `references`, which give each linked page its title and URL.

use crate::languages::swift::model::{DocPage, Parts, Relation};
use crate::languages::swift::parser::Generator;
use serde_json::{Map, Value};

/// The `references` of a document, keyed by identifier.
type Refs<'a> = Option<&'a Map<String, Value>>;

/// Whether an input is a DocC render JSON document: an object with a `metadata` object and an
/// `identifier` whose URL is a `doc://` one.
pub(crate) fn is_render(text: &str) -> bool {
    text.trim_start().starts_with('{')
        && serde_json::from_str::<Value>(text).is_ok_and(|doc| {
            doc.get("metadata").is_some_and(Value::is_object)
                && identifier(&doc).is_some_and(|url| url.starts_with("doc://"))
        })
}

/// Reads one render JSON document into the page model, or none for a document that documents no
/// symbol and no module (an article, an API collection).
pub(crate) fn read(text: &str) -> Option<DocPage> {
    let doc: Value = serde_json::from_str(text).ok()?;
    let meta = doc.get("metadata")?;
    let refs = doc.get("references").and_then(Value::as_object);
    let platforms: &[Value] = meta
        .get("platforms")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice);
    DocPage::new(Parts {
        generator: Generator::DoccArchive,
        heading: text_of(meta, "roleHeading")?,
        url: identifier(&doc)?.to_string(),
        ancestors: ancestors(&doc, refs),
        title: text_of(meta, "title")?,
        tokens: tokens(&doc),
        platforms: availability(platforms),
        constraints: constraints(meta),
        deprecated: platforms.iter().any(|p| flag(p, "deprecated")),
        synthesized: text_of(meta, "externalID").is_some_and(|id| id.contains("::SYNTHESIZED::")),
        requirement: flag(meta, "required").then(|| "Required".to_string()),
        source: meta
            .pointer("/remoteSource/url")
            .and_then(Value::as_str)
            .map(String::from),
        prose: prose(&doc, refs),
        relations: relations(&doc, refs),
    })
}

/// The string a key of an object holds.
fn text_of(object: &Value, key: &str) -> Option<String> {
    object.get(key)?.as_str().map(String::from)
}

/// Whether a key of an object is set to true.
fn flag(object: &Value, key: &str) -> bool {
    object.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// The URL of the document's own identifier.
fn identifier(doc: &Value) -> Option<&str> {
    doc.pointer("/identifier/url")?.as_str()
}

/// The sections of a document of one kind, such as `declarations` or `content`.
fn sections<'a>(doc: &'a Value, kind: &'static str) -> impl Iterator<Item = &'a Value> {
    let all = doc.get("primaryContentSections");
    all.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(move |s| s.get("kind").and_then(Value::as_str) == Some(kind))
}

/// The title of a referenced page, or the last segment of its identifier when the references do
/// not hold it.
fn title_of(refs: Refs, id: &str) -> String {
    let title = refs
        .and_then(|r| r.get(id))
        .and_then(|r| r.get("title"))
        .and_then(Value::as_str);
    title.map_or_else(
        || id.rsplit('/').next().unwrap_or(id).to_string(),
        String::from,
    )
}

/// The key of the page a referenced identifier links to, when its URL points below `documentation/`.
fn link_of(refs: Refs, id: &str) -> Option<String> {
    let url = refs.and_then(|r| r.get(id))?.get("url")?.as_str()?;
    DocPage::url_key(url)
}

/// The titles of the page's ancestors along its first path, the module first.
fn ancestors(doc: &Value, refs: Refs) -> Vec<String> {
    let path = doc.pointer("/hierarchy/paths/0").and_then(Value::as_array);
    let ids = path.into_iter().flatten().filter_map(Value::as_str);
    ids.map(|id| title_of(refs, id)).collect()
}

/// The tokens of the first Swift declaration, each its class and its text. A class that is not a
/// token class is plain text, and an empty text is dropped.
fn tokens(doc: &Value) -> Vec<(String, String)> {
    let declarations: Vec<&Value> = sections(doc, "declarations")
        .filter_map(|s| s.get("declarations")?.as_array())
        .flatten()
        .collect();
    let is_swift = |d: &&Value| {
        let languages = d.get("languages").and_then(Value::as_array);
        languages.is_some_and(|l| l.iter().any(|x| x.as_str() == Some("swift")))
    };
    let declaration = declarations
        .iter()
        .copied()
        .find(is_swift)
        .or(declarations.first().copied());
    let Some(tokens) = declaration.and_then(|d| d.get("tokens")?.as_array()) else {
        return vec![];
    };
    tokens
        .iter()
        .filter_map(|t| {
            let text = t.get("text")?.as_str()?;
            let class = token_class(t.get("kind")?.as_str()?);
            (!text.is_empty()).then(|| (class.to_string(), text.to_string()))
        })
        .collect()
}

/// The token class of a render JSON token kind. The kinds DocC writes are the classes the reader
/// names, and any other kind is plain text.
fn token_class(kind: &str) -> &'static str {
    match kind {
        "keyword" => "keyword",
        "identifier" => "identifier",
        "typeIdentifier" => "typeIdentifier",
        "attribute" => "attribute",
        "genericParameter" => "genericParameter",
        "externalParam" => "externalParam",
        "internalParam" => "internalParam",
        _ => "text",
    }
}

/// The availability texts of the platforms: each that introduces the symbol as `macOS 12.0+`, and
/// each that marks it unavailable as `macOS unavailable`.
fn availability(platforms: &[Value]) -> Vec<String> {
    platforms
        .iter()
        .filter_map(|p| {
            let name = p.get("name")?.as_str()?;
            if flag(p, "unavailable") {
                return Some(format!("{name} unavailable"));
            }
            let version = p.get("introducedAt")?.as_str()?;
            Some(format!("{name} {version}+"))
        })
        .collect()
}

/// The constraints of the extension that declares a member, from `metadata.conformance`: the code
/// and text pieces of its `constraints`, joined as the page shows them.
fn constraints(meta: &Value) -> Option<String> {
    let items = meta.pointer("/conformance/constraints")?.as_array()?;
    let text: String = items
        .iter()
        .filter_map(|item| item.get("code").or_else(|| item.get("text"))?.as_str())
        .collect();
    let text = text.trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// The abstract, then the body paragraphs: the top-level paragraphs of the content, which leaves
/// out the lists and asides, as the rendered reader does.
fn prose(doc: &Value, refs: Refs) -> Vec<String> {
    let summary = doc.get("abstract").map(|items| inline(items, refs));
    let paragraphs = sections(doc, "content")
        .filter_map(|s| s.get("content")?.as_array())
        .flatten()
        .filter(|b| b.get("type").and_then(Value::as_str) == Some("paragraph"))
        .filter_map(|b| b.get("inlineContent"))
        .map(|items| inline(items, refs));
    summary.into_iter().chain(paragraphs).collect()
}

/// The text of inline content: text and code spans as they are written, and a reference as the
/// title of the page it names.
fn inline(items: &Value, refs: Refs) -> String {
    let items = items.as_array().map_or(&[][..], Vec::as_slice);
    items
        .iter()
        .map(|item| match item.get("type").and_then(Value::as_str) {
            Some("reference") => item
                .get("identifier")
                .and_then(Value::as_str)
                .map_or(String::new(), |id| title_of(refs, id)),
            _ => item
                .get("text")
                .or_else(|| item.get("code"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
        })
        .collect()
}

/// The `conformsTo` and `inheritsFrom` relationships, each entry linking to the page its identifier
/// names.
fn relations(doc: &Value, refs: Refs) -> Vec<Relation> {
    let sections = doc.get("relationshipsSections").and_then(Value::as_array);
    sections
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let kind = match s.get("type")?.as_str()? {
                "conformsTo" => "conformsTo",
                "inheritsFrom" => "inheritsFrom",
                _ => return None,
            };
            Some((kind, s.get("identifiers")?.as_array()?))
        })
        .flat_map(|(kind, ids)| {
            let ids = ids.iter().filter_map(Value::as_str);
            let relation = |id: &str| Relation {
                kind,
                link: link_of(refs, id),
                text: title_of(refs, id),
            };
            ids.map(relation).collect::<Vec<_>>()
        })
        .collect()
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
