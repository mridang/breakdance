//! Unit tests for `reader`, kept beside the private code they check.

use super::*;

struct Empty;

impl Dialect for Empty {
    type Sig = ();
    fn objects(&self, _page: &Page) -> Result<Vec<Entry<()>>> {
        Ok(vec![Entry::new("module", "pkg".into(), vec![], ())])
    }
}

#[test]
fn the_reader_returns_what_its_dialect_reads() {
    let objects = Reader { dialect: Empty }
        .objects(&Page::parse("<p>x</p>"))
        .unwrap();
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].name, "pkg");
}
