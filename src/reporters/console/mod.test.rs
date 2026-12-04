use super::*;
use crate::reporters::tests::{Capture, Fixture};

#[test]
fn check_prints_one_block_per_snapshot_and_says_so_when_clean() {
    let report = Report::check(vec![
        ("a.json".to_string(), vec![]),
        (
            "b.json".to_string(),
            vec![Fixture::dependency_leak(), Fixture::internal_leak()],
        ),
    ]);
    let expected = "a.json: no findings
b.json: 2 finding(s)

dependency_leak
  public symbol: demo.lib.Client#headers()
  exposed type:  dep.Headers
  origin:        external
  path:          demo.lib.Client#headers() -> dep.Headers
  allow it with: allow_external = [\"dep.*\"]

internal_leak
  public symbol: demo.lib.Client#peek()
  exposed type:  demo.lib.Internals
  origin:        internal
  path:          demo.lib.Client#peek() -> demo.lib.Internals
";
    assert_eq!(Capture::render(&Console, &report), expected);
}

#[test]
fn ir_check_prints_one_tab_separated_line_per_finding() {
    let report = Report::ir(vec![
        Fixture::breaking(Some("client.go"), Some(12)),
        Fixture::breaking(None, None),
    ]);
    let expected = "breaking\tOBJECT_DECLARATION_REMOVED\tclient.go:12\tpublic Function p.f was \
        removed\nbreaking\tOBJECT_DECLARATION_REMOVED\t-\tpublic Function p.f was removed\n";
    assert_eq!(Capture::render(&Console, &report), expected);
}

#[test]
fn ir_check_with_no_findings_prints_nothing() {
    assert_eq!(Capture::render(&Console, &Report::ir(vec![])), "");
}
