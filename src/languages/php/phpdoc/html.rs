//! phpDocumentor HTML as page objects. A page is read through `ClassPage` (a class page) or
//! `FilePage` (a file page of namespace-level functions). Each page object wraps the element it
//! reads: `Article` for an `article`, `MemberSection` for a class member, `Signature` for the
//! signature block, `ParamList` and `ParamSection` for the arguments, `TypeText` for a type
//! fragment, `FoundIn` for the `found in` aside and `Summary` for the docblock summary. The
//! selectors are constants on the type that reads them. The values read are the typed input of
//! `crate::languages::php::input`.

mod article;
mod class_labels;
mod class_page;
mod element;
mod file_page;
mod found_in;
mod function_section;
mod member_kind;
mod member_section;
mod param_list;
mod param_section;
mod signature;
mod summary;
mod type_text;

pub(crate) use class_page::ClassPage;
pub(crate) use file_page::FilePage;
