//! TypeScript parser tests: html supertypes.

use crate::common::*;
use breakdance::model::*;

#[test]
fn html_hierarchy_and_implements_give_supertypes_and_inherited_members() {
    let animal = html_page(
        &[],
        "Animal",
        "Class Animal",
        r##"<section class="tsd-panel"><h4>Implements</h4><ul class="tsd-hierarchy"><li><a
        href="../interfaces/Shape.html">Shape</a></li></ul></section>"##,
    );
    let shape = html_page(&[], "Shape", "Interface Shape", "");
    let dog = html_page(
        &[],
        "Dog",
        "Class Dog",
        r##"<section class="tsd-panel tsd-hierarchy"><h4>Hierarchy</h4><ul class="tsd-hierarchy">
<li class="tsd-hierarchy-item"><a href="Animal.html">Animal</a><ul class="tsd-hierarchy">
<li class="tsd-hierarchy-item"><span
class="tsd-hierarchy-target">Dog</span></li></ul></li></ul></section>
<section class="tsd-panel tsd-member tsd-is-inherited"><h3 id="count"><span>count</span></h3>
<div class="tsd-signature"><span class="tsd-kind-property">count</span>: <span
class="tsd-signature-type">number</span></div>
<aside class="tsd-sources"><p>Inherited from <a href="Animal.html">Animal</a>.<a
href="Animal.html#count">count</a></p></aside></section>"##,
    );
    let s = html_snapshot(&[animal, shape, dog]);

    let dog = sym(&s, "Dog");
    assert_eq!(dog.supertypes.len(), 1);
    assert_eq!(dog.supertypes[0].relation, "extends");
    assert_eq!(dog.supertypes[0].ty.text, "Animal");
    assert_eq!(dog.supertypes[0].ty.target.as_deref(), Some("Animal"));
    let animal = sym(&s, "Animal");
    assert_eq!(
        (
            animal.supertypes[0].relation.as_str(),
            animal.supertypes[0].ty.text.as_str()
        ),
        ("implements", "Shape")
    );
    assert_eq!(sym(&s, "Dog#count").ext["inherited_from"], "Animal#count");
}

#[test]
fn html_overloads_and_accessors_follow_the_json_ids() {
    let f = html_page(
        &[],
        "f",
        "Function f",
        r##"<section class="tsd-panel"><ul class="tsd-signatures">
<li><div class="tsd-signature">f(a: string): void</div><div class="tsd-description"></div></li>
<li><div class="tsd-signature">f(a: number): void</div><div
class="tsd-description"></div></li></ul></section>"##,
    );
    let box_page = html_page(
        &[],
        "Box",
        "Class Box",
        r##"<section class="tsd-panel tsd-member"><h3 id="size"><span>size</span></h3>
<ul class="tsd-signatures"><li><div class="tsd-signature">get size(): number</div></li>
<li><div class="tsd-signature">set size(v: number)</div></li></ul></section>
<section class="tsd-panel tsd-member"><h3 id="id"><span>id</span></h3>
<ul class="tsd-signatures"><li><div
class="tsd-signature">get id(): string</div></li></ul></section>"##,
    );
    let s = html_snapshot(&[f, box_page]);
    assert_eq!(sym(&s, "f(string)").kind, Kind::Function);
    assert_eq!(sym(&s, "f(number)").kind, Kind::Function);
    let size = sym(&s, "Box#size");
    assert_eq!(size.ext["accessor"], "get/set");
    assert!(!size.modifiers.iter().any(|m| m == "readonly"));
    let id = sym(&s, "Box#id");
    assert_eq!(id.ext["accessor"], "get");
    assert_eq!(id.modifiers, vec!["readonly"]);
}
