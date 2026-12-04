//! Declarative page specs. A language describes a page as const values: a `PageSpec` holds the
//! type's own `Record` of fields and its `Section`s of members, each member read with a `Record`.
//! The engine reads any page that follows the spec into plain `Values`, so the language only
//! turns those values into its own model. Selectors are CSS, relative to the element they read.
//! A section can nest child sections under each member, found by DOM containment, by heading
//! level, or inside an enclosing ancestor, so a module's members hold its classes and each class
//! holds its methods.

mod field;
mod member;
mod page_spec;
mod page_values;
mod read;
mod record;
mod section;
mod value;
mod values;
mod walk;

pub use field::Field;
pub use member::Member;
pub use page_spec::PageSpec;
pub use page_values::PageValues;
pub use read::Read;
pub use record::Record;
pub use section::Section;
pub use value::Value;
pub use values::Values;

#[cfg(test)]
#[path = "example.test.rs"]
mod example;
