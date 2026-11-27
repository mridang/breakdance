"""Render a Python package to HTML with mkdocstrings-python, the way its own docs site does.

Usage (run with the venv interpreter from run.sh):
    render.py <source-root> <package> <out-dir>

The package is the directory `<source-root>/<package>`. Every module in it gets one page: a
mkdocs markdown file with a single `::: <dotted.module>` directive, so each rendered page holds
one module's members. The site is built with `mkdocs build`, and the HTML pages are left in
`<out-dir>` (one `index.html` per module, under a directory named after the module path).

The options keep the page complete enough to read the API from: annotations and return types
are shown in the signatures, private members are not filtered out, and members without
docstrings are shown. Inherited members are not listed on subclass pages; the super-ast adapter
materialises them from the bases, as it does for a Griffe dump.

mkdocstrings-python prints a positional-only `/` marker only when a parameter follows it, so a
signature whose last parameter is positional-only would lose the marker. `templates/` overrides its
signature template to print the trailing `/` too. The renderer also drops `self`/`cls` from method
signatures. The adapter reads what is left.
"""

import subprocess
import sys
import tempfile
from pathlib import Path

import yaml

TEMPLATES = Path(__file__).resolve().parent / "templates"

OPTIONS = {
    "filters": [],
    "show_source": False,
    "show_signature_annotations": True,
    "show_bases": True,
    "members_order": "source",
    "show_if_no_docstring": True,
    "inherited_members": False,
}


def modules_of(root: Path, package: str) -> list[str]:
    """Dotted names of every module under `root/package` (the package itself included)."""
    base = root / package
    names = []
    for path in sorted(base.rglob("*.py")):
        rel = path.relative_to(root).with_suffix("")
        parts = list(rel.parts)
        if parts[-1] == "__init__":
            parts = parts[:-1]
        names.append(".".join(parts))
    return names


def main(argv: list[str]) -> int:
    if len(argv) != 4:
        print(__doc__, file=sys.stderr)
        return 2
    root, package, out = Path(argv[1]).resolve(), argv[2], Path(argv[3]).resolve()
    modules = modules_of(root, package)
    if not modules:
        print(f"no python modules under {root / package}", file=sys.stderr)
        return 1
    with tempfile.TemporaryDirectory(prefix="mkdocs-python-") as tmp:
        tmp = Path(tmp)
        docs = tmp / "docs"
        docs.mkdir()
        nav = []
        for mod in modules:
            page = mod.replace(".", "-") + ".md"
            (docs / page).write_text(f"# {mod}\n\n::: {mod}\n")
            nav.append({mod: page})
        config = {
            "site_name": package,
            "docs_dir": str(docs),
            "site_dir": str(out),
            "use_directory_urls": True,
            "nav": nav,
            "plugins": [
                {
                    "mkdocstrings": {
                        "custom_templates": str(TEMPLATES),
                        "handlers": {
                            "python": {
                                "paths": [str(root)],
                                "options": OPTIONS,
                            }
                        }
                    }
                }
            ],
        }
        cfg = tmp / "mkdocs.yml"
        cfg.write_text(yaml.safe_dump(config, sort_keys=False))
        subprocess.run(
            [sys.executable, "-m", "mkdocs", "build", "-q", "-f", str(cfg)],
            check=True,
        )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
