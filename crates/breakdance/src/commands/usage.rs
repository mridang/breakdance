pub const USAGE: &str = "usage:
  breakdance import <language> <input>... [--format html] [-o out.json] [--db store.db]
    (an <input> may be a directory: every .html/.htm file below it is read;
     with --db the raw input and every fact are stored as a new revision, and without -o the
     revision id is printed instead of the snapshot)
  breakdance check [<snapshot.json>...] [--db store.db [--revision <id|latest>]]
      [--policy policy.toml] [--reporter <name>[:<path>]]... [--source-root <dir>] [--all-reaching]
    (--reporter is repeatable or takes a comma-separated list; names: console, sarif, github,
     json; --format text|json is a deprecated alias for console and json; --source-root puts
     <dir> in front of every reported path that does not already start with it)
  breakdance verify <input>... <language> [--format html] [--examples N]
  breakdance verify --db store.db [--revision <id|latest>] [--examples N]
    (re-reads the stored raw input and lists every HTML text node that no stored
     row represents)
  breakdance ir import <language> <input>... [--format html] --db <file.db>
    (writes the snapshot of the inputs into the normalised IR tables and prints its id)
  breakdance ir check <old.db>#<snapshot> <new.db>#<snapshot> --language <language> \
  [--reporter <name>[:<path>]]... [--source-root <dir>] [--repo-files <list>] [--repo-files-base <list>]
    (runs every rule registered for the language and reports the findings with the
     selected reporters; exit 1 when a finding is breaking; --repo-files names a text file with
     one repository file path per line, and each reported file is then the one listed file the
     documentation points at, or none; --repo-files-base lists the files of the old snapshot's revision, which
     a symbol that was removed is placed in, and defaults to --repo-files)
  breakdance ir rules --language <language>
    (lists the rules registered for the language)

exit codes (check, verify, ir check): 0 clean, 1 findings or unrepresented values, 2 usage or I/O \
error";
