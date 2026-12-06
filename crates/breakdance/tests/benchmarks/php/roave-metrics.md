# PHP benchmark: Roave BackwardCompatibilityCheck cases

The cases come from the unit tests of [Roave BackwardCompatibilityCheck](https://github.com/Roave/BackwardCompatibilityCheck)
(commit e6c5ec4). Each data-provider row of a `DetectChanges` test becomes one case, `cases/<id>/old.php` and
`new.php`, holding the test's whole old and new fixture source, so parents, traits and interfaces are present.
394 rows are runnable; the other 223 have no reflected symbol on either side or no message list.

## Labels

Each Roave test checks one detector, so its expected list only says what that one detector reports. A row that
another detector would flag (a class that became an interface, in the `ClassBecameAbstract` test) is labelled
compatible there. `labels.tsv` therefore re-labels every case with Roave's whole checker: the detector chain
from `bin/roave-backward-compatibility-check.php`, run on the two fixtures. A case is `BREAKING` when that chain
reports a change about the case's `target` symbol (the class, or the member of a class, the row is about).
The CLI chain covers classes only; functions get the function checks Roave applies to methods of final classes
(a function cannot be overridden), plus parameter names. `roave_test_label` keeps the test's own label and
`roave_messages` the whole-chain messages for the target.

Of 394 cases, 39 move from compatible to breaking (another detector reports them) and 9 move from breaking to
compatible (private members, which the whole chain does not report).

## Running

For each case, phpDocumentor 3.10.0 writes HTML for each side, `breakdance ir import php <out>/classes
<out>/files --format html` reads it, and `breakdance ir check --language php --reporter json:-` compares the
two. A case is predicted breaking when a breaking finding names its target or a member of a class target.
`ir-html-results.tsv` holds the outcome per case. phpDocumentor takes about one second and 100 MB per side;
the import and check take under 0.1 seconds each.
