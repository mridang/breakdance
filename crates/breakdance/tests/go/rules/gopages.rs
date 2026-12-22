//! Findings read from gopages package pages, for the changes the pages show that leave every caller
//! compiling and for the neighbouring changes that still break them.

use crate::common::html_findings;

/// The gopages page of the package `ex.com/m/p`, with the file `a.go` and the given body.
pub fn page(body: &str) -> String {
    page_at("ex.com/m/p", body)
}

/// The gopages page of the package at `path`, with the file `a.go` and the given body.
pub fn page_at(path: &str, body: &str) -> String {
    format!(
        "<html><head><title>p - GoPages</title></head><body><h1>Package p</h1>\
         <div id=\"pkg-files\"><a href=\"/src/{path}/a.go.html\">a.go</a></div>{body}</body></html>"
    )
}

/// A function heading with its declaration.
pub fn func(name: &str, decl: &str) -> String {
    format!(
        "<h2 id=\"{name}\">func <a href=\"/src/ex.com/m/p/a.go.html#L3\">{name}</a></h2><pre>{decl}</pre>"
    )
}

/// A type heading with its declaration.
pub fn ty(name: &str, decl: &str) -> String {
    format!(
        "<h2 id=\"{name}\">type <a href=\"/src/ex.com/m/p/a.go.html#L5\">{name}</a></h2><pre>{decl}</pre>"
    )
}

/// A method heading with its declaration.
pub fn method(owner: &str, name: &str, decl: &str) -> String {
    format!(
        "<h3 id=\"{owner}.{name}\">func ({owner}) <a href=\"/src/ex.com/m/p/a.go.html#L9\">{name}</a></h3><pre>{decl}</pre>"
    )
}

/// A constants section with one declaration block.
pub fn consts(decl: &str) -> String {
    format!("<h2 id=\"pkg-constants\">Constants</h2><pre>{decl}</pre>")
}

/// The messages of the findings between the bodies of two versions of the package.
pub fn messages(old: &str, new: &str) -> Vec<String> {
    let found = html_findings(&[&page(old)], &[&page(new)]);
    found.into_iter().map(|f| f.message).collect()
}

/// Asserts that the change between the two bodies is not reported.
pub fn silent(old: &str, new: &str) {
    let found = messages(old, new);
    assert!(found.is_empty(), "reported {found:?}");
}

/// Asserts that the change between the two bodies is reported, with a message that has `word`.
pub fn reported(old: &str, new: &str, word: &str) {
    let found = messages(old, new);
    assert!(
        found.iter().any(|message| message.contains(word)),
        "{word:?} not in {found:?}"
    );
}

#[test]
fn renaming_the_type_parameters_of_a_function_is_not_reported() {
    silent(
        &func("Map", "func Map[T, U any](v T, f func(T) U) U"),
        &func("Map", "func Map[A, B any](v A, f func(A) B) B"),
    );
}

#[test]
fn changing_a_type_that_uses_a_renamed_type_parameter_is_reported() {
    let old = func("Map", "func Map[T, U any](v T, f func(T) U) U");
    reported(
        &old,
        &func("Map", "func Map[A, B any](v []A, f func(A) B) B"),
        "parameter v",
    );
    reported(
        &old,
        &func("Map", "func Map[A, B any](v A, f func(A) B) string"),
        "now returns string",
    );
    reported(
        &old,
        &func("Map", "func Map[A, B any](v B, f func(A) B) B"),
        "parameter v",
    );
}

#[test]
fn renaming_the_type_parameter_of_a_method_receiver_is_not_reported() {
    silent(
        &(ty("Ring", "type Ring[T any] struct{}")
            + &method("Ring", "Get", "func (r Ring[T]) Get() T")),
        &(ty("Ring", "type Ring[E any] struct{}")
            + &method("Ring", "Get", "func (r Ring[E]) Get() E")),
    );
    silent(
        &(ty("Ring", "type Ring[T any] struct{}")
            + &method("Ring", "Get", "func (r Ring[T]) Get() T")),
        &(ty("Ring", "type Ring[T any] struct{}")
            + &method("Ring", "Get", "func (r Ring[E]) Get() E")),
    );
}

#[test]
fn changing_the_result_of_a_method_on_a_renamed_receiver_is_reported() {
    reported(
        &(ty("Ring", "type Ring[T any] struct{}")
            + &method("Ring", "Get", "func (r Ring[T]) Get() T")),
        &(ty("Ring", "type Ring[E any] struct{}")
            + &method("Ring", "Get", "func (r Ring[E]) Get() int")),
        "now returns int",
    );
}

#[test]
fn renaming_the_type_parameter_of_a_type_is_not_reported_but_changing_its_bound_is() {
    let decl = |name: &str, bound: &str| {
        ty(
            "Box",
            &format!("type Box[{name} {bound}] struct{{ V {name} }}"),
        )
    };
    silent(&decl("T", "any"), &decl("E", "any"));
    reported(&decl("T", "any"), &decl("E", "comparable"), "Box");
}

#[test]
fn a_constant_written_as_its_folded_value_is_not_a_change() {
    silent(&consts("const Six = 2 * 3"), &consts("const Six = 6"));
    silent(&consts("const Six = 6"), &consts("const Six = 2 * 3"));
    silent(&consts("const Mask = 0x10"), &consts("const Mask = 16"));
}

#[test]
fn a_constant_whose_folded_value_differs_is_reported() {
    reported(
        &consts("const Six = 2 * 3"),
        &consts("const Six = 7"),
        "Six changed from 6 to 7",
    );
    reported(
        &consts("const Six = 6"),
        &consts("const Six = 2 * 4"),
        "Six changed from 6 to 8",
    );
}

#[test]
fn an_alias_retargeted_to_another_alias_of_the_same_type_is_not_reported() {
    let aliases = |chain: &str| {
        ty("Base2", "type Base2 = int") + &ty("Chain", &format!("type Chain = {chain}"))
    };
    silent(&aliases("int"), &aliases("Base2"));
    silent(&aliases("Base2"), &aliases("int"));
}

#[test]
fn an_alias_retargeted_to_another_type_is_reported() {
    let aliases = |chain: &str| {
        ty("Base2", "type Base2 = int")
            + &ty("Other", "type Other = string")
            + &ty("Named", "type Named int")
            + &ty("Chain", &format!("type Chain = {chain}"))
    };
    reported(&aliases("Base2"), &aliases("Other"), "Chain");
    reported(&aliases("int"), &aliases("Other"), "Chain");
    reported(&aliases("Base2"), &aliases("Named"), "Chain");
}
