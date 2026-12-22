use super::*;

/// A listing of `text`, numbered from `first`.
fn listing(first: u32, text: &str) -> Listing {
    Listing::new(first, text.lines().map(String::from).collect())
}

const MODULE: &str = "import os

LIMIT: int = 5
\"\"\"LIMIT = 9 is what a docstring may say,
OTHER = 1\"\"\"
PLAIN=2
TWICE = 1
TWICE = 2
LIMITED = 3


@cached
def run(a):
    return a
";

#[test]
fn a_block_numbered_one_too_high_is_placed_where_its_text_is() {
    let block = listing(13, "@cached\ndef run(a):\n    return a");
    let found = listing(1, MODULE).anchored(&block).map(|l| l.first());
    assert_eq!(found, Some(12));
}

#[test]
fn a_block_numbered_correctly_stays_on_its_line() {
    let block = listing(12, "@cached\ndef run(a):\n    return a");
    let found = listing(1, MODULE).anchored(&block).map(|l| l.first());
    assert_eq!(found, Some(12));
}

#[test]
fn a_block_whose_text_is_not_at_its_number_has_no_place() {
    let block = listing(12, "def elsewhere():\n    pass");
    assert!(listing(1, MODULE).anchored(&block).is_none());
}

#[test]
fn a_block_past_the_end_of_the_listing_has_no_place() {
    let block = listing(900, "def run(a):");
    assert!(listing(1, MODULE).anchored(&block).is_none());
}

#[test]
fn variables_are_found_only_where_one_statement_declares_them() {
    let cases = [
        ("LIMIT", 0, Some(3)),
        ("PLAIN", 0, Some(6)),
        ("TWICE", 0, None),
        ("OTHER", 0, None),
        ("MISSING", 0, None),
        ("LIMIT", 4, None),
    ];
    for (name, indent, line) in cases {
        assert_eq!(listing(1, MODULE).variable(name, indent), line, "{name}");
    }
}

#[test]
fn a_comparison_is_not_a_declaration() {
    assert_eq!(listing(1, "x == 1").variable("x", 0), None);
}

#[test]
fn a_function_is_on_its_def_line_below_its_decorators() {
    let class = "class C:
    size = 1

    @property
    @other(
        1,
    )
    def name(self):
        return 1

    @name.setter
    def name(self, value):
        pass

    async def bare (self):
        pass";
    let class = listing(20, class);
    assert_eq!(class.function("name", 4), Some(27));
    assert_eq!(class.function("bare", 4), Some(34));
    assert_eq!(class.function("nam", 4), None);
    assert_eq!(class.variable("size", 4), Some(21));
    assert_eq!(class.indent(), 0);
}

#[test]
fn an_object_is_declared_on_the_line_below_its_decorators() {
    let cases = [
        ("@cached\ndef run(a):\n    return a", 31),
        ("    @staticmethod\n    def make():\n        pass", 31),
        ("@hook(\n    first=True,\n)\nasync def run():\n    pass", 33),
        ("@dataclass\n@final\nclass C:\n    pass", 32),
        ("def bare():\n    pass", 30),
        ("@orphan", 30),
    ];
    for (text, line) in cases {
        assert_eq!(listing(30, text).declaration(), line, "{text}");
    }
}

#[test]
fn the_header_of_a_class_is_its_lines_up_to_the_colon_without_spaces() {
    let block = listing(
        7,
        "@final\nclass Typed(\n    TypedDict, total=False\n):\n    one: int",
    );
    assert_eq!(
        block.class_header().as_deref(),
        Some("classTyped(TypedDict,total=False):")
    );
}

#[test]
fn a_comment_after_the_header_is_not_part_of_it() {
    let block = listing(1, "class C(Base):  # total=False\n    pass");
    assert_eq!(block.class_header().as_deref(), Some("classC(Base):"));
}

#[test]
fn a_block_that_declares_no_class_has_no_class_header() {
    assert_eq!(listing(1, "def run(a):\n    return a").class_header(), None);
}

#[test]
fn the_decorators_of_a_block_are_its_lines_before_the_definition() {
    let block = listing(
        36,
        "    @property\n    @abc.abstractmethod\n    def two(self) -> int: ...",
    );
    assert_eq!(block.decorators(), ["@property", "@abc.abstractmethod"]);
}

#[test]
fn a_block_that_opens_with_its_definition_has_no_decorators() {
    assert!(
        listing(1, "def run(a):\n    return a")
            .decorators()
            .is_empty()
    );
}
