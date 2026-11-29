//! Expression helpers for the path strings and the hidden-symbol test.

use super::super::columns::exists_in;
use super::super::names::{HiddenSym, PATH_SEPARATOR_CODE};
use sea_query::{Expr, Func, SimpleExpr};

/// Whether a node is a hidden (non-public-API) symbol.
pub(super) fn hidden(node: Expr) -> SimpleExpr {
    Expr::exists(exists_in(HiddenSym::Table, HiddenSym::Id, node))
}

pub(super) fn separator() -> Expr {
    Func::cust("char").arg(PATH_SEPARATOR_CODE).into()
}

pub(super) fn joined(path: Expr, next: Expr) -> Expr {
    Func::cust("concat").args([path, separator(), next]).into()
}

/// `sep || x || sep`, so a whole node id can be searched for inside a path.
pub(super) fn joined_ends(x: Expr) -> Expr {
    Func::cust("concat")
        .args([separator(), x, separator()])
        .into()
}
