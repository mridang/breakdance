//! Builds symbols from the object entries the TypeScript dialect reads: pages, classes, members,
//! callables and properties, all on the HTML context that knows every page and every used id.

use super::*;

mod base;
mod callable;
mod classes;
mod pages;
mod props;
