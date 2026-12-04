//! Reads YARD's HTML pages (`yard doc`, default template) into the input the converter takes.
//!
//! `Pages` reads the set of pages and `YardPage` reads one page: its title names the YARD version,
//! and its heading names the class or module. `ClassPage` turns that object into one `Entry`. Its
//! `PageBody` is the content element that lists the members, through `Summary`, `ConstantList`,
//! `MemberDetails` with its `Heading`, `Member` and `Attribute`, `Docstring`, `TagList` and the
//! `Field`s of the definition lists. Each page object reads its selectors from constants on its
//! own type, and reads the children of an element through `Element`.

mod attribute;
mod child;
mod class_page;
mod constant;
mod constant_list;
mod definition_list;
mod dialect;
mod docstring;
mod element;
mod example;
mod field;
mod heading;
mod listed;
mod member;
mod member_details;
mod note;
mod page_body;
mod page_kind;
mod pages;
mod param_list;
mod source_code;
mod source_location;
mod summary;
mod tag_item;
mod tag_list;
mod yard_page;

pub(crate) use pages::Pages;
