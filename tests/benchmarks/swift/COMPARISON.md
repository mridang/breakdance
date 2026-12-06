# Swift breakage detection: SwiftPM diagnose vs breakdance IR rules

The same 25 cases as `comparison.tsv`: 15 breaking, 10 non-breaking, split 13 tuning and 12 held-out (from `research/heldout-split.tsv`). The corpus is committed under `cases/<case>/{old,new}` (Package.swift and sources only) and the labels are in `labels.tsv`.

Labels come from `swift package diagnose-api-breaking-changes 1.2.3` (SwiftPM 6.2.4) run on each case. Two labels differ from the SwiftPM run. c18_var_to_let is relabelled BREAKING, because a consumer that assigns `count = 5` compiles against the old module and fails against the new one (`swiftc -I old -L old -lLib consumer.swift` exits 0, `swiftc -I new -L new -lLib consumer.swift` exits 1 with "cannot assign to value: 'count' is a 'let' constant"). spm06_nonvended_target keeps the SwiftPM label COMPATIBLE and is marked IMPOSSIBLE_HTML (below). For spm01 to spm06 the fixtures are SwiftPM's own `Fixtures/Miscellaneous/APIDiff` packages, and the expected outcomes agree with its `APIDiffTests`. The c-series cases were written by hand and labelled only by SwiftPM, with no SwiftPM test to check them against.

| Column | Split | TP | FN | FP | TN | IMPOSSIBLE_HTML |
|---|---|---|---|---|---|---|
| IR, HTML (DocC) | tuning | 7 | 0 | 0 | 5 | 1 |
| IR, HTML (DocC) | held-out | 8 | 0 | 0 | 4 | 0 |

Every breaking case is caught, and no compatible case gets a breaking finding, except spm06, which the HTML cannot decide (see IMPOSSIBLE_HTML below). Review-severity findings are not counted as breaking.

## IMPOSSIBLE_HTML: spm06_nonvended_target

In spm06 only `Qux` changes: its `public let x` becomes private, and `Qux` is in no product. Whether a module is vended is recorded only in `Package.swift` (products), never in the symbol graph or the DocC pages. The rendered old and new sites were compared page by page keyed by the canonical URL. The bar, baz and foo pages are identical apart from a transient `no-transition` CSS class on the sidebar, and no rendered page mentions products or vending. The only content change is the removed `qux/qux/x/` page. The IR therefore reports OBJECT_DECLARATION_REMOVED for `Qux.Qux.x`, which is correct as a source change but not as a break for any vended product. Closing this gap needs the package description as an input, which the brief excludes.

## Running

The steps below rebuild the results from the committed corpus. They use the system Swift 6.2.4 toolchain, the Xcode `docc` and Google Chrome for DOM rendering, and the debug binary of breakdance.

1. Label a case. In `cases/<case>/` make a git repo with the `old` tree committed and tagged `1.2.3`, copy the `new` tree over it, then run `swift package diagnose-api-breaking-changes 1.2.3`. An "API breakage" line means BREAKING, and exit 0 with "No breaking changes" means COMPATIBLE.
2. For each side, dump the symbol graphs with `swift package dump-symbol-graph --skip-synthesized-members --skip-inherited-docs` in that side's directory.
3. Convert the symbol graphs to a static DocC site: `xcrun docc convert <catalog> --additional-symbol-graph-dir <symbolgraph> --output-path <site> --transform-for-static-hosting --hosting-base-path ""`.
4. Serve the site on a local port with `python3 -m http.server`. For each `documentation/**/index.html` (the URL with a trailing `/`, no `index.html`), dump the DOM with headless Chrome (`--headless=new --no-sandbox --virtual-time-budget=30000 --dump-dom`, each run with its own `--user-data-dir` and a timeout). Save the output as `page-NN.html` for that side.
5. Import both sides as HTML into one database and check: `breakdance ir import swift <side>/*.html --format html --db <case>.db` for old and new, then `breakdance ir check <db>#<old> <db>#<new> --language swift`. Exit 0 is NOT_BREAKING and exit 1 is BREAKING.
6. Score: TP is BREAKING with a breaking finding, FN is BREAKING with none, FP is COMPATIBLE with a breaking finding, TN is COMPATIBLE with none. Record the outcomes in `ir-html-results.tsv`.
