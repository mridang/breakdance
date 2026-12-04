//! Records the sources of the member pages of a `dart doc` package.

use super::context::Cx;
use super::page::Page;

/// Records the source of every member page by (owner, name), so that a class or library page can
/// read the annotations and `factory` of its members while it is parsed.
pub(super) fn collect_member_decls(kinds: &[Option<Page>], cx: &mut Cx) {
    for page in kinds.iter().flatten() {
        if let Page::Member {
            owner,
            name,
            source,
        } = page
        {
            cx.member_decl
                .entry((owner.clone(), name.clone()))
                .or_insert_with(|| source.clone());
        }
    }
}
