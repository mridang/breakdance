//! The sections of a type page, read in page order: its declaration, docs, type parameters and
//! the members under each heading.

use super::member_entry::MemberEntry;
use super::pending::Pending;
use super::region::Region;
use super::section_kind::SectionKind;
use super::type_body::TypeBody;

/// The body sections of a type article. Each `h3` opens a section, each `h4` with a `data-uid`
/// opens a member, and a `h5` says what the next `pre` or `table` belongs to.
pub(crate) struct Sections<'a> {
    article: Region<'a>,
}

impl<'a> Sections<'a> {
    const SECTIONS: &'static str = "h3, h4, h5, pre, table, div.summary";
    const FIELD_NAME: &'static str = "td:first-child";
    const TYPE_PARAM_NAME: &'static str = "span.parametername";

    pub(crate) fn new(article: Region<'a>) -> Self {
        Self { article }
    }

    /// Reads the type's declaration, docs, type parameters and members from its sections.
    pub(crate) fn read(&self) -> TypeBody {
        let mut body = TypeBody::default();
        let mut section: Option<SectionKind> = None;
        let mut current: Option<usize> = None;
        let mut pending = Pending::Nothing;
        for el in self.article.all(Self::SECTIONS) {
            match el.value().name() {
                "h3" => {
                    section = SectionKind::of(el.value().attr("id").unwrap_or(""));
                    current = None;
                    pending = Pending::Nothing;
                }
                "h4" => {
                    let Some(u) = el.value().attr("data-uid") else {
                        continue;
                    };
                    let kind = section.map_or("", SectionKind::kind);
                    body.members.push(MemberEntry::heading(u, kind).into_item());
                    current = Some(body.members.len() - 1);
                    pending = Pending::Nothing;
                }
                "h5" => pending = Pending::of(el),
                "pre" => match std::mem::take(&mut pending) {
                    Pending::Decl => {
                        if let Some(i) = current {
                            body.members[i].sig.decl = Region(el).raw_text();
                        }
                    }
                    Pending::Syntax => body.decl = Region(el).raw_text(),
                    _ => {}
                },
                "table" => {
                    let p = std::mem::take(&mut pending);
                    if p == Pending::TypeParams {
                        let names = Region(el).all(Self::TYPE_PARAM_NAME);
                        let names = names.into_iter().map(|e| Region(e).text()).collect();
                        match current {
                            Some(i) => body.members[i].sig.tparams = names,
                            None => body.tparams = names,
                        }
                    } else if p == Pending::Nothing
                        && current.is_none()
                        && section == Some(SectionKind::Field)
                    {
                        for td in Region(el).all(Self::FIELD_NAME) {
                            let decl = Region(td).text();
                            body.members.push(MemberEntry::case(decl).into_item());
                        }
                    }
                }
                _ => {
                    let t = Region(el).text();
                    match current {
                        Some(i) => body.members[i].docs = Some(t),
                        None => body.docs = t,
                    }
                }
            }
        }
        body
    }
}
