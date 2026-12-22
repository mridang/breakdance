# Benchmark snapshot

This file records the numbers from the benchmark runs so they do not have to be rerun. A run is
only repeated when the code under test changes. Each row names where the result came from.

Counts are TP (breaking change caught), FN (breaking change missed), FP (false alarm) and TN
(non-breaking case left alone). "IR" is the typed rules over the IR (`breakdance ir check`).

## Relabels of 2026-12-14: one severity per rule

Every rule now has one severity in all languages. Two cases changed with it, so their labels changed.
Only the .NET and Ruby cases were run again.

| Language | Cases | Caught | Missed | False alarms | Clean |
| --- | --- | --- | --- | --- | --- |
| .NET | 19 | 15 | 0 | 0 | 4 |
| Ruby | 22 | 13 | 1 | 0 | 8 |

- **.NET, `18-return-type-changed`:** now breaking. An assembly built against `int Count()` throws
  `MissingMethodException` against `long Count()`.
- **Ruby, `09-default-value-changed`:** now breaking. A caller that omits the argument gets another
  value. The call does not fail, so the change is one of behavior.

## Run of 2026-12-05: PHP and rule parity

PHP is scored on the 394 Roave cases in `tests/benchmarks/php/` (see `roave-metrics.md`). Each case is
labelled with Roave's whole checker and scored per symbol. PHP reads phpDocumentor HTML only; the XML
input was removed. Every language also has the rules of its PHP counterparts (rule parity, see the
README), and every language stays at zero false alarms.

The counts below come from each language's `ir-html-results.tsv`. "Missed" is the FN count. "Impossible
from HTML" counts the cases whose deciding fact is not in the page; the Go and Python cases are FN rows,
so they are also in "Missed". Dart's four ERR cases produced no HTML and are not scored.

| Language | Cases | Caught | Missed | False alarms | Clean | Impossible from HTML | ERR |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PHP | 394 | 175 | 0 | 1 | 212 | 6 | 0 |
| Rust | 287 | 188 | 83 | 0 | 16 | 0 | 0 |
| Swift | 25 | 15 | 0 | 0 | 9 | 1 | 0 |
| Dart | 30 | 15 | 0 | 0 | 11 | 0 | 4 |
| .NET | 19 | 14 | 0 | 0 | 5 | 0 | 0 |
| Ruby | 22 | 12 | 1 | 0 | 9 | 0 | 0 |
| TypeScript | 20 | 13 | 0 | 0 | 7 | 0 | 0 |
| Go | 32 | 15 | 1 | 0 | 16 | 1 | 0 |
| Python | 39 | 27 | 1 | 0 | 11 | 1 | 0 |
| Java | 69 | 40 | 0 | 0 | 29 | 0 | 0 |

PHP's 181 breaking cases are 175 caught and 6 impossible. Its 213 compatible cases give one false alarm: `P362` (`publicDocblockToDifferentDocblock`), where the page shows a docblock `@var` type like a native one, so a change of the documented type is reported although Roave ignores docblocks.

IMPOSSIBLE_HTML cases, one reason each:

- PHP `P109`, `P112` and `P113` (`becameNoDiscard` and two variants): `#[\NoDiscard]` is not in the page. Both sides
  have no `#[` and the function articles are byte-identical.
- PHP `P322` (`ClassBecomingReadonly`): a class-level `readonly` is not in the page. The property renders
  the same on both sides.
- PHP `P371` and `P373` (docblock versus native property types): the old and new articles are
  byte-identical, or the type shown is `mixed`, so the source of the type is not visible.
- Swift `spm06_nonvended_target`: product membership is only in `Package.swift`.
- Go `whole` (counted as missed): it depends on an unexported method that pkgsite does not render.
- Python `diff-33` (counted as missed): the return annotation is not rendered in the default run, which
  has `show_signature_annotations` off.

## Run of 2026-12-05: HTML only, zero false alarms

Scored on HTML input only, from the per-language `ir-html-results.tsv` files. Java, Dart and Python
case sources are now kept in `tests/benchmarks/<lang>/cases/` with `labels.tsv`. PHP is in the
PHP and rule parity run above.

| Language | Cases | Caught | Missed | False alarms | Notes |
| --- | --- | --- | --- | --- | --- |
| Rust | 287 | 188 | 83 | 0 | 15 cases built with `RUSTC_BOOTSTRAP=1` on stable 1.96. `associated_items_hidden_from_public_api` relabelled breaking. The misses need rule families not yet written (defaulted generics, repr, auto traits, features). |
| Swift | 25 | 15 | 0 | 0 | `c18_var_to_let` relabelled breaking. `spm06_nonvended_target` is IMPOSSIBLE_HTML. |
| Dart | 30 | 15 | 0 | 0 | Cases from dart_apitool's test suite and real pub packages; every public library is read. `experimental_removed` and `sqflite_common_2_3_to_2_4_ignore_required` relabelled breaking. 4 ERR, no HTML produced: dartdoc aborts on `enum_add_ctor_tostring`, `enum_remove_ctor_tostring` and `native_data_assets`, and `static_add`'s upstream source is invalid Dart. |
| .NET | 19 | 14 | 0 | 0 | |
| Ruby | 22 | 12 | 1 | 0 | Missed: case 22, an RBS-only type. Case 09 is review severity only. |
| TypeScript | 20 | 13 | 0 | 0 | |
| Go | 32 | 15 | 1 | 0 | The miss is `whole`, IMPOSSIBLE_HTML: pkgsite does not render unexported methods. |
| Python | 39 | 27 | 1 | 0 | With `show_source` on (the default). diff-33 is missed in the default render (IMPOSSIBLE_HTML). With `show_source` off: 24 caught, 0 false alarms, and diff-15, diff-16 and diff-19 are IMPOSSIBLE_HTML. |
| Java | 69 | 40 | 0 | 0 | Rebuilt from japicmp's test base; identical with and without `-linksource`. Annotation cases not included (japicmp gives no verdict for them). |
| PHP | 394 | 174 | 0 | 0 | Scored in the 2026-12-05 PHP and rule parity run above. |

Relabels, each with the proof that the new label is right:

- **Rust, `associated_items_hidden_from_public_api`:** now breaking. A consumer calling
  `reader().read_inferred()` compiles against the old version and fails against the new with E0599.
- **Dart, `experimental_removed` and `sqflite_common_2_3_to_2_4_ignore_required`:** now breaking. A
  consumer calling the removed `ClassD.newMethod()`, and an implementer of `DatabaseExecutor`, compile
  against one side and fail against the other.
- **Swift, `c18_var_to_let`:** now breaking. With swiftc 6.2.4, `var s = S(); s.a = 5` compiles against
  the old module and fails against the new with "cannot assign to property: 'a' is a 'let' constant".

IMPOSSIBLE_HTML cases (the fact is not in the page, so no HTML run can decide them):

- **Go, `whole`:** the deciding fact is the unexported method `m1` on `WI1` and `WS1`, which pkgsite never renders.
- **Swift, `spm06_nonvended_target`:** product membership is only in `Package.swift`, and no rendered
  page says whether `Qux` is vended.
- **Python, diff-33 in the default render:** the return annotation is not on the page, so RETURN_TYPE_CHANGED cannot see it.
- **Python, diff-15, diff-16 and diff-19 with `show_source` off:** their pages are byte-identical to
  pages of compatible changes, because mkdocstrings drops a trailing `/` from headings.

The sections below are historical: their JSON inputs no longer exist, so they cannot be rerun.

## Comparison with the original tools (same cases)

- **Java, japicmp 0.27.0:** tuning 15 / 0 / 0 / 11, held-out 15 / 0 / 0 / 9. IR HTML and IR JSON
  match japicmp on every scored case. The Java rules were written against all 50 cases, so the
  held-out result is not clean. Source: `tests/benchmarks/java/comparison.tsv` at commit 387f267. The file was deleted in the 2026-12-05 run.
- **Swift, SwiftPM diagnose:** SwiftPM matches its labels by construction (tuning 6 / 0 / 0 / 7,
  held-out 8 / 0 / 0 / 4). IR HTML: tuning 4 / 2 / 1 / 6, held-out 8 / 0 / 0 / 4. IR JSON identical
  to HTML. Misses: c07 (protocol requirement added) and c14 (generic constraint added). False alarm:
  spm06 (change only in a non-vended target). Source: `tests/benchmarks/swift/` (commit e2da8b4).

## IR rules against the old numbers (same cases, from the workers' reports)

- **Go:** HTML tuning 8 of 8, held-out 6 of 8, 0 false alarms. JSON 8 of 8 on both halves. Native
  diff on JSON: 9 of 16 strict, 15 of 16 lenient.
- **Python:** HTML 27 of 27, JSON 27 of 27, 0 false alarms. Labels are Griffe's own.
- **TypeScript:** 12 of 13 caught, 2 false alarms, identical on HTML and JSON. Same as the old Cozo rules.
- **Java:** 15 of 15 on both halves, identical on HTML and JSON. Contaminated held-out (see above).
- **Swift:** 12 of 14 caught, 1 false alarm, identical on HTML and JSON. Same as the old Cozo rules.
- **Dart:** HTML 4 of 4 tuning, 6 of 6 held-out; 3 false alarms in total; 8 cases ERR on HTML
  (Flutter SDK missing, dart doc crashes). Analyzer JSON has 4 false alarms.
- **.NET:** 14 of 14 caught on HTML and on JSON, 1 false alarm in held-out (case 06). Old native diff:
  8 of 14.
- **PHP:** JSON 74 of 117 caught with 124 false alarms; HTML 64 of 117 with 113 false alarms and 66
  ERR. Old Cozo: 71 of 117 on JSON, 60 on HTML. Most false alarms come from how the labels are scoped.
- **Rust:** IR recall about 0.57 to 0.59 on HTML and JSON, precision about 0.99. Native diff: about
  0.44 to 0.49. Old Cozo: 0.15 to 0.17. Only 92 of 270 breaking cases come from ported lints; most of
  the recall comes from OBJECT_DECLARATION_REMOVED. HTML has 18 ERR (nightly-only `#![feature]`).
- **Ruby:** ours only, no original baseline (see the 2026-11-29 run below).

## Run of 2026-11-29: original tools against ours, per language

Every language now has an original-tool result and ours in both modes, except where a row says otherwise.
Counts are caught / missed / false alarms over the cases that produced a verdict; ERR cases are left out
and named in the last column with the reason. Ours is `breakdance ir import` then `ir check`, run with the
debug build (`target/debug/breakdance`). The release binary does not start (it links a nix libiconv that is
missing here). Per-case rows are in each language's `benchmarks/` folder (`ir-html-results.tsv`,
`ir-json-results.tsv`, and the original tool's own file).

| Language | Original tool | Cases | Original (caught / missed / false alarms) | Ours JSON | Ours HTML | Errors remaining |
| --- | --- | --- | --- | --- | --- | --- |
| C# (.NET) | ApiCompat 8.0.428 | 19 | 12 / 2 / 1 | 14 / 0 / 1 | 14 / 0 / 1 | Ours: none. Original: one case returned `review` and is excluded, not an error. |
| Dart | dart_apitool 0.23.2 | 27 | 10 / 0 / 6 (4 ERR) | 10 / 0 / 4 (4 ERR) | 9 / 1 / 3 (8 ERR) | Ours JSON: pub get needs the Flutter SDK (cloud_firestore, device_info_plus_platform_interface, xterm 2.5pre); pub get cannot resolve the pre-null-safety xterm 1.3 under Dart 3.13. Ours HTML: the same four, plus dart doc 9.0.6 crashes on two enums with constructors (enum_add/remove_ctor_tostring), aborts on a name collision in static_add, and raises a RangeError on the old side of native_data_assets. Original: the same Flutter and pre-null-safety causes. |
| Go | apidiff | 32 | 16 / 0 / 0 | 16 / 0 / 0 | 14 / 2 / 0 | None. The two generic-method cases failed the original because their go.mod says go 1.22; the original was run on a scratch copy with only the go directive set to 1.27. |
| Java | japicmp 0.27.0 | 52 (50 scored) | 30 / 0 / 0 | 30 / 0 / 2 (2 ERR) | 30 / 0 / 2 (2 ERR) | C002 and C034 do not compile, so there is no dump for ours (ERR) and the original did not run them. |
| PHP | Roave BackwardCompatibilityCheck | 328 | 85 / 31 / 130 (1 ERR) | 83 / 34 / 129 | 73 / 44 / 120 | Ours: none. Original: MethodParameterAddedTest addedParameterBeforeVariadicParameter gave no verdict line. |
| Python | griffe check | 39 | 23 / 4 / 0 | 27 / 0 / 0 | 27 / 0 / 0 | None. |
| Ruby | not run | 22 | not run | 13 / 0 / 1 | 12 / 1 / 1 | Original not run: the repository has no Ruby compatibility tool. YARD only generates documentation, and the native diff engine that scored Ruby was removed in bb5c408. Ours: none. |
| Rust | cargo-semver-checks 0.51.0 | 287 | 198 / 72 / 0 (6 ERR) | 172 / 98 / 3 | 174 / 96 / 2 | Ours: none. Original: six proc-macro-only crates ("no crates with library targets selected"). |
| Swift | SwiftPM diagnose | 25 | 14 / 0 / 0 | 12 / 2 / 3 | 12 / 2 / 3 | None. |
| TypeScript | API Extractor 7.60.2 | 20 | 12 / 1 / 4 | 13 / 0 / 2 | 13 / 0 / 2 | None. |

What changed in this run, by gap:

- Rust: the rustdoc JSON and `cargo doc` HTML inputs are regenerated for all 287 cases (nightly rustdoc, format version 61) and kept under `scratchpad/bench-rust`. Four cases had errored and were rerun. `dependency_warnings_with_deny` and `semver_trick_self_referential` needed their sibling path dependencies copied in; `broken_rustdoc` needed `--cap-lints=warn` because the crate denies `missing_docs` and broken links. `infinite_importable_paths` overflowed the stack in the importer: a module that re-exports its parent (`pub use super::nested;` inside `nested`) recursed with a longer path each time. The walk in `src/languages/rust/mod.rs` now stops at a module already on the current chain. That case still gives a JSON false alarm, which an acyclic variant also gives, so it is a separate modelling gap (a function re-exported from a private module is reported as removed).
- Ruby: YARD 0.9.46 is installed in the scratchpad gem folder (`scratchpad/ruby-gems`). `emit.rb` needs rbs, which the system Ruby 2.6 cannot install, so it runs under the scratchpad Ruby 3.4 devbox environment. YARD HTML and emit JSON were generated for all 22 cases and imported into one db per case.
- Dart: the JSON and HTML inputs were regenerated for the errored cases. The HTML leg documents only the entry library, the one the JSON extractor reads, because the test packages hold several libraries that export the same names. Git sources are cloned whole so sibling path dependencies resolve, and `example` apps are removed before pub get because they depend on the package by path.
- Go original: `tests/benchmarks/go/apidiff-metrics.md` still describes the earlier run with 2 ERR; `apidiff-results.tsv` has the rerun.
- Go: the HTML pages from the earlier pkgsite pass (`scratchpad/bench-go/out/<case>/{old,new}.html`) were already on disk for all 32 cases; the 24 HTML cases with no kept input now import and check.
- PHP: the HTML adapter only read class pages, so the 66 function-only slices (phpDocumentor writes them to `files/`) errored. `src/languages/php/phpdoc.rs` now reads function articles from file pages, and treats `mixed` as no declared return type. That reading misses `@internal` functions and attributes, which phpDocumentor HTML does not render, so those cases are FN (30) and the two `ShouldNotBeDetected` cases, whose oracle says compatible, give FP (2). No case timed out under the 600 second limit.

## Not completed

- Ruby original tool: not run (see the table). Nothing in the repository compares Ruby APIs any more.
- Rust original tool: six proc-macro-only crates are not checkable by cargo-semver-checks.
- Dart: 4 JSON and 8 HTML cases remain ERR for the reasons in the table. Flutter SDK is not in the scratch environment, and dart doc 9.0.6 fails on enums with constructors, a name collision and a RangeError.
- Java: C002 and C034 do not compile in the corpus.
- PHP original (Roave): one case gives no verdict line.
- Unit tests: no `cargo test` was run, as instructed. The walk fix in `src/languages/rust/mod.rs` and the function reader in `src/languages/php/phpdoc.rs` have no unit test yet; per the repository's test rules they belong in the mirror test files, and were not added in this run.

## Notes

- Every held-out number that was tuned after seeing results is marked in its source. None of the
  held-out splits is fully clean.
- Native diff numbers are from the old engine, which has been removed. They are kept here only for
  comparison.
