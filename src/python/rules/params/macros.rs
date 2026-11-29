//! The macro that declares one PARAMETER_* rule: its id, message and the detail check it runs.

macro_rules! parameter_rule {
    ($(#[$meta:meta])* $name:ident, $id:literal, $message:literal, $detail:ident) => {
        $(#[$meta])*
        pub struct $name;

        impl Rule for $name {
            fn category(&self) -> crate::ir::rule::Category {
                crate::ir::category_table::category_of(self.id())
            }

            fn id(&self) -> &'static str {
                $id
            }

            fn severity(&self) -> Severity {
                Severity::Breaking
            }

            fn message(&self) -> &'static str {
                $message
            }

            fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
                check_pairs(self, conn, pair, $detail)
            }
        }
    };
}
