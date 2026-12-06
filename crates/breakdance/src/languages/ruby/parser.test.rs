//! Unit tests for `parser`, kept beside the code they check.

use super::*;

/// A page is RDoc's when it carries RDoc's relative-path script, and YARD's otherwise.
#[test]
fn a_page_names_the_generator_that_wrote_it() {
    assert_eq!(
        Generator::of("<script>var rdoc_rel_prefix = \"./\";</script>"),
        Generator::Rdoc
    );
    assert_eq!(
        Generator::of("<title>Class: Rich - YARD 0.9.46</title>"),
        Generator::Yard
    );
}
