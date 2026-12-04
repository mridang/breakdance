//! The `ts_rule!` macro that declares a TypeScript rule struct whose check is one search over the
//! two loaded sides.

/// Declares a rule struct whose check loads both sides and renders the hits of one search function.
macro_rules! ts_rule {
    ($(#[$doc:meta])* $name:ident, $id:literal, $message:literal, $search:path) => {
        $(#[$doc])*
        pub struct $name;

        impl crate::ir::rule::Rule for $name {
            fn category(&self) -> crate::ir::rule::Category {
                crate::ir::category_table::category_of(self.id())
            }

            fn id(&self) -> &'static str {
                $id
            }

            fn severity(&self) -> crate::ir::rule::Severity {
                crate::ir::rule::Severity::Breaking
            }

            fn message(&self) -> &'static str {
                $message
            }

            fn check(
                &self,
                conn: &rusqlite::Connection,
                pair: crate::ir::rule::SnapshotPair,
            ) -> anyhow::Result<Vec<crate::ir::rule::Finding>> {
                let old = crate::languages::typescript::rules::side::Side::load(conn, pair.old)?;
                let new = crate::languages::typescript::rules::side::Side::load(conn, pair.new)?;
                Ok(crate::languages::typescript::rules::hit::findings(
                    self,
                    $search(&old, &new),
                ))
            }
        }
    };
}

pub(crate) use ts_rule;
