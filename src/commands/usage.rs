pub const USAGE: &str = "usage:
  super-ast import <language> <input>... [--format json|html|xml] [-o out.json] [--db store.db]
    (an <input> may be a directory: every .html/.htm file below it is read;
     with --db the raw input and every fact are stored as a new revision, and without -o the
     revision id is printed instead of the snapshot)
  super-ast check [<snapshot.json>...] [--db store.db [--revision <id|latest>]]
      [--policy policy.toml] [--format text|json] [--all-reaching]
  super-ast verify <input>... <language> [--format json|html|xml] [--examples N]
  super-ast verify --db store.db [--revision <id|latest>] [--examples N]
    (re-reads the stored raw input and lists every JSON leaf or HTML text node that no stored
     row represents)
  super-ast ir import <language> <input>... [--format json|html|xml] --db <file.db>
    (writes the snapshot of the inputs into the normalised IR tables and prints its id)
  super-ast ir check <old.db>#<snapshot> <new.db>#<snapshot> --language <language> [--format \
  text|json]
    (runs every rule registered for the language; exit 1 when a finding is breaking)
  super-ast ir rules --language <language>
    (lists the rules registered for the language)

exit codes (check, verify, ir check): 0 clean, 1 findings or unrepresented values, 2 usage or I/O \
error";
