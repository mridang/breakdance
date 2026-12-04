//! The kind of a member article of a class page: a method, a property or a constant.

use super::article::Article;

/// The kind of a member article, from its `-method`, `-property` or `-constant` token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MemberKind {
    Method,
    Property,
    Constant,
}

impl MemberKind {
    /// The member kind of an article, or `None` when it carries none of the three tokens.
    pub(crate) fn of(article: &Article) -> Option<Self> {
        [
            ("method", MemberKind::Method),
            ("property", MemberKind::Property),
            ("constant", MemberKind::Constant),
        ]
        .into_iter()
        .find(|(token, _)| article.has_token(token))
        .map(|(_, kind)| kind)
    }
}
