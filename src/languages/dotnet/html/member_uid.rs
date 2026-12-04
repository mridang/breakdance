//! A member uid (`Ns.T.M(System.Int32,System.String)`), read for its parameter uids.

use crate::languages::dotnet::text::split::split_args;

/// The uid of a member entry.
pub(crate) struct MemberUid<'a>(pub(crate) &'a str);

impl MemberUid<'_> {
    /// The parameter uids in the uid's parameter list; `None` when the uid has none.
    pub(crate) fn params(&self) -> Option<Vec<String>> {
        let open = self.0.find('(')?;
        let close = self.0.rfind(')')?;
        (close > open).then(|| split_args(&self.0[open + 1..close]))
    }
}
