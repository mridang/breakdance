# Griffe breakage check on the Python benchmark cases

This run applies Griffe's own breakage finder to the 39 labelled cases, the set taken from Griffe's `test_diff.py`. Griffe 1.14.0 was installed from PyPI into a project-local venv running Python 3.9.6. The labels come from Griffe's own tests, so Griffe matching them is expected by construction. The run still covers every case, and the per-case output is in `griffe-results.tsv`.

The command was `griffe-venv/bin/python bench-python/griffe_check.py cases.jsonl cases/ out.json`. The `griffe check` CLI compares two git refs, not two directories, so the harness calls `griffe.find_breaking_changes(old, new)` on each case's `old/` and `new/` package. That is the same engine the CLI runs.

| Metric | Count |
| --- | --- |
| TP | 23 |
| FN | 4 |
| FP | 0 |
| TN | 12 |
| ERR | 0 |

The expected breaking total is 27, so recall is 23/27 (0.852) and precision is 23/23 (1.0). ERR is 0, so no case failed to load or run.

The four false negatives are `diff-02` and `diff-03`, where a base class is replaced by a different one, `diff-08`, where the base is replaced through an import alias, and `override-base-first-override-changes`, where a subclass override drops a parameter. Griffe's own test file expects a breakage for each of them. Griffe 1.14.0 reports none. The labels may come from a newer Griffe than the 1.14.0 release. A check of the source tree at scratchpad griffe-src was not completed, because that tree requires Python 3.11 or later and the project venv has 3.9.
