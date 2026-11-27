//! Datalog breakage engine: loads two super_ast snapshots into an in-memory CozoDB and runs the
//! rule files (`rules/shared` and `languages/<lang>/rules`: shared prelude, then a language's prelude, then one query per kind).

use anyhow::{Result, anyhow};
use cozo::{DataValue, DbInstance, NamedRows, ScriptMutability};
use serde_json::Value as J;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Splits a rule file into named sections (`%% name`); `---` separates statements inside one.
pub fn sections(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let (mut name, mut stmt) = (String::new(), String::new());
    let flush = |name: &str, stmt: &mut String, out: &mut BTreeMap<String, Vec<String>>| {
        if !stmt.trim().is_empty() {
            out.entry(name.to_string())
                .or_default()
                .push(std::mem::take(stmt));
        }
        stmt.clear();
    };
    for line in text.lines() {
        if let Some(n) = line.strip_prefix("%% ") {
            flush(&name, &mut stmt, &mut out);
            name = n.trim().to_string();
        } else if line.trim() == "---" {
            flush(&name, &mut stmt, &mut out);
        } else {
            stmt.push_str(line);
            stmt.push('\n');
        }
    }
    flush(&name, &mut stmt, &mut out);
    out
}

fn statements(text: &str) -> Vec<String> {
    sections(text).remove("").unwrap_or_default()
}

fn s(j: &J) -> String {
    j.as_str().unwrap_or("").to_string()
}

#[derive(Default)]
struct Rows {
    sym: Vec<J>,
    param: Vec<J>,
    ret: Vec<J>,
    base: Vec<J>,
    alias: Vec<J>,
    attr: Vec<J>,
    /// Modifier words (`final`, `abstract`, `static`, `readonly`, ...) per symbol: php, rust, java, typescript, swift, dart.
    modifier: Vec<J>,
    /// PHP only: `ext.returns_by_ref` for every callable, false when absent.
    retref: Vec<J>,
    /// Rust only: symbols carrying a `deprecated` note.
    deprec: Vec<J>,
    /// Rust only: `ext.dyn_compatible` for every trait.
    dyncompat: Vec<J>,
    /// Rust only: `ext.has_stripped_fields` for every struct and union (false when absent).
    stripped: Vec<J>,
}

fn collect(ver: &str, snap: &J, r: &mut Rows) {
    for sy in snap["symbols"].as_array().into_iter().flatten() {
        let id = s(&sy["id"]);
        r.sym.push(J::Array(vec![
            ver.into(),
            id.clone().into(),
            s(&sy["kind"]).into(),
            sy["visibility"].as_str().unwrap_or("unknown").into(),
            sy["parent"].as_str().unwrap_or("").into(),
            sy["internal"].as_bool().unwrap_or(false).into(),
            s(&sy["name"]).into(),
        ]));
        if let Some(t) = sy["ext"]["alias_of"].as_str() {
            r.alias
                .push(J::Array(vec![ver.into(), id.clone().into(), t.into()]));
        }
        for (i, b) in sy["supertypes"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            r.base.push(J::Array(vec![
                ver.into(),
                id.clone().into(),
                (i as i64).into(),
                s(&b["ty"]["text"]).into(),
            ]));
        }
        for m in sy["modifiers"].as_array().into_iter().flatten() {
            r.modifier
                .push(J::Array(vec![ver.into(), id.clone().into(), s(m).into()]));
        }
        if sy["signature"].is_object() {
            r.retref.push(J::Array(vec![
                ver.into(),
                id.clone().into(),
                sy["ext"]["returns_by_ref"]
                    .as_bool()
                    .unwrap_or(false)
                    .into(),
            ]));
            for (i, p) in sy["signature"]["params"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
            {
                r.param.push(J::Array(vec![
                    ver.into(),
                    id.clone().into(),
                    (i as i64).into(),
                    s(&p["name"]).into(),
                    s(&p["kind"]).into(),
                    s(&p["ty"]["text"]).into(),
                    p["optional"].as_bool().unwrap_or(false).into(),
                    p["default"].as_str().unwrap_or("").into(),
                ]));
            }
            if !sy["signature"]["returns"].is_null() {
                r.ret.push(J::Array(vec![
                    ver.into(),
                    id.clone().into(),
                    s(&sy["signature"]["returns"]["text"]).into(),
                ]));
            }
        }
        // Rust only (loaded in `load`): deprecation, trait object safety, and struct/union private fields.
        if !sy["deprecated"].is_null() {
            r.deprec.push(J::Array(vec![ver.into(), id.clone().into()]));
        }
        if sy["kind"].as_str() == Some("trait") {
            r.dyncompat.push(J::Array(vec![
                ver.into(),
                id.clone().into(),
                sy["ext"]["dyn_compatible"]
                    .as_bool()
                    .unwrap_or(false)
                    .into(),
            ]));
        }
        if matches!(sy["kind"].as_str(), Some("struct") | Some("union")) {
            r.stripped.push(J::Array(vec![
                ver.into(),
                id.clone().into(),
                sy["ext"]["has_stripped_fields"]
                    .as_bool()
                    .unwrap_or(false)
                    .into(),
            ]));
        }
        if sy["signature"].is_null() && (!sy["ty"].is_null() || !sy["value"].is_null()) {
            r.attr.push(J::Array(vec![
                ver.into(),
                id.into(),
                s(&sy["ty"]["text"]).into(),
                sy["value"].as_str().unwrap_or("").into(),
            ]));
        }
    }
}

pub struct Finding {
    pub kind: String,
    pub sym: String,
    pub detail: String,
}

pub struct Engine {
    db: DbInstance,
    rules: RulesSource,
}

impl Engine {
    pub fn new(rules: RulesSource) -> Result<Self> {
        let db = DbInstance::new("mem", "", Default::default()).map_err(|e| anyhow!("{e:?}"))?;
        Ok(Engine { db, rules })
    }

    fn run(
        &self,
        script: &str,
        params: BTreeMap<String, DataValue>,
        m: ScriptMutability,
    ) -> Result<NamedRows> {
        self.db
            .run_script(script, params, m)
            .map_err(|e| anyhow!("{e:?}\n--- script ---\n{script}"))
    }

    fn run_file(&self, rel: &str, section: &str) -> Result<()> {
        let text = self.rules.read(rel)?;
        let secs = sections(&text);
        let list = if section.is_empty() {
            statements(&text)
        } else {
            secs.get(section).cloned().unwrap_or_default()
        };
        for st in list {
            self.run(&st, BTreeMap::new(), ScriptMutability::Mutable)
                .map_err(|e| anyhow!("{rel} [{section}]: {e}"))?;
        }
        Ok(())
    }

    /// Creates the relations and inserts both snapshots.
    pub fn load(&self, old: &J, new: &J, lang: &str) -> Result<()> {
        self.run_file("shared/schema.cozo", "")?;
        self.run_file(&format!("{lang}/schema.cozo"), "")?;
        let mut rows = Rows::default();
        collect("old", old, &mut rows);
        collect("new", new, &mut rows);
        let put = |name: &str, data: &Vec<J>, script: &str| -> Result<()> {
            let mut p = BTreeMap::new();
            p.insert(name.to_string(), DataValue::from(J::Array(data.clone())));
            self.run(script, p, ScriptMutability::Mutable).map(|_| ())
        };
        put(
            "r",
            &rows.sym,
            "?[ver, id, kind, vis, parent, internal, name] <- $r :put sym {ver, id => kind, vis, parent, internal, name}",
        )?;
        put(
            "r",
            &rows.param,
            "?[ver, sym, pos, name, pkind, ty, optional, default] <- $r :put param {ver, sym, pos => name, pkind, ty, optional, default}",
        )?;
        put(
            "r",
            &rows.ret,
            "?[ver, sym, ty] <- $r :put ret {ver, sym => ty}",
        )?;
        put(
            "r",
            &rows.base,
            "?[ver, sym, pos, base_ty] <- $r :put base {ver, sym, pos => base_ty}",
        )?;
        put(
            "r",
            &rows.alias,
            "?[ver, id, target] <- $r :put alias {ver, id => target}",
        )?;
        put(
            "r",
            &rows.attr,
            "?[ver, sym, ty, value] <- $r :put attr {ver, sym => ty, value}",
        )?;
        // `modif` is declared by php, rust and java schema files. typescript, swift and dart schema
        // files do not declare it, so the loader creates it here before filling it.
        if matches!(lang, "typescript" | "swift" | "dart") {
            self.run(
                ":create modif {ver: String, sym: String, modifier: String}",
                BTreeMap::new(),
                ScriptMutability::Mutable,
            )?;
        }
        if matches!(
            lang,
            "php" | "rust" | "java" | "typescript" | "swift" | "dart"
        ) {
            put(
                "r",
                &rows.modifier,
                "?[ver, sym, modifier] <- $r :put modif {ver, sym, modifier}",
            )?;
        }
        if lang == "php" {
            put(
                "r",
                &rows.retref,
                "?[ver, sym, byref] <- $r :put retref {ver, sym => byref}",
            )?;
        }
        // Rust-only relations, created by rust/schema.cozo.
        if lang == "rust" {
            put(
                "r",
                &rows.deprec,
                "?[ver, sym] <- $r :put deprec {ver, sym}",
            )?;
            put(
                "r",
                &rows.dyncompat,
                "?[ver, sym, ok] <- $r :put dyncompat {ver, sym => ok}",
            )?;
            put(
                "r",
                &rows.stripped,
                "?[ver, sym, v] <- $r :put stripped {ver, sym => v}",
            )?;
        }
        Ok(())
    }

    /// Runs the shared and language preludes, then every kind section of `<lang>/breakages.cozo`.
    pub fn check(&self, lang: &str) -> Result<Vec<Finding>> {
        self.run_file("shared/members.cozo", "prelude")?;
        self.run_file(&format!("{lang}/kinds.cozo"), "prelude")?;
        let text = self.rules.read(&format!("{lang}/breakages.cozo"))?;
        let mut out = Vec::new();
        for (kind, stmts) in sections(&text).into_iter().filter(|(k, _)| !k.is_empty()) {
            for st in stmts {
                let r = self
                    .run(&st, BTreeMap::new(), ScriptMutability::Immutable)
                    .map_err(|e| anyhow!("{kind}: {e}"))?;
                for row in r.rows {
                    let g = |i: usize| match &row[i] {
                        DataValue::Str(x) => x.to_string(),
                        o => format!("{o:?}"),
                    };
                    out.push(Finding {
                        kind: kind.clone(),
                        sym: g(0),
                        detail: g(1),
                    });
                }
            }
        }
        out.sort_by(|a, b| (&a.kind, &a.sym, &a.detail).cmp(&(&b.kind, &b.sym, &b.detail)));
        Ok(out)
    }
}

/// Kinds listed in `<lang>/breaking.txt`.
pub fn breaking_kinds(rules: &RulesSource, lang: &str) -> Result<Vec<String>> {
    Ok(rules
        .read(&format!("{lang}/breaking.txt"))?
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect())
}

/// Where the `.cozo` rule files come from: a directory on disk, or the copy embedded at build time.
pub enum RulesSource {
    Dir(PathBuf),
    Embedded,
}

macro_rules! embed {
    ($(($k:literal, $p:literal)),* $(,)?) => {
        &[$(($k, include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $p)))),*]
    };
}

const EMBEDDED: &[(&str, &str)] = embed![
    ("shared/schema.cozo", "rules/shared/schema.cozo"),
    ("shared/members.cozo", "rules/shared/members.cozo"),
    ("python/schema.cozo", "languages/python/rules/schema.cozo"),
    ("python/kinds.cozo", "languages/python/rules/kinds.cozo"),
    (
        "python/breakages.cozo",
        "languages/python/rules/breakages.cozo"
    ),
    ("python/breaking.txt", "languages/python/rules/breaking.txt"),
    ("go/schema.cozo", "languages/go/rules/schema.cozo"),
    ("go/kinds.cozo", "languages/go/rules/kinds.cozo"),
    ("go/breakages.cozo", "languages/go/rules/breakages.cozo"),
    ("go/breaking.txt", "languages/go/rules/breaking.txt"),
    ("php/schema.cozo", "languages/php/rules/schema.cozo"),
    ("php/kinds.cozo", "languages/php/rules/kinds.cozo"),
    ("php/breakages.cozo", "languages/php/rules/breakages.cozo"),
    ("php/breaking.txt", "languages/php/rules/breaking.txt"),
    ("java/schema.cozo", "languages/java/rules/schema.cozo"),
    ("java/kinds.cozo", "languages/java/rules/kinds.cozo"),
    ("java/breakages.cozo", "languages/java/rules/breakages.cozo"),
    ("java/breaking.txt", "languages/java/rules/breaking.txt"),
    ("rust/schema.cozo", "languages/rust/rules/schema.cozo"),
    ("rust/kinds.cozo", "languages/rust/rules/kinds.cozo"),
    ("rust/breakages.cozo", "languages/rust/rules/breakages.cozo"),
    ("rust/breaking.txt", "languages/rust/rules/breaking.txt"),
    (
        "typescript/schema.cozo",
        "languages/typescript/rules/schema.cozo"
    ),
    (
        "typescript/kinds.cozo",
        "languages/typescript/rules/kinds.cozo"
    ),
    (
        "typescript/breakages.cozo",
        "languages/typescript/rules/breakages.cozo"
    ),
    (
        "typescript/breaking.txt",
        "languages/typescript/rules/breaking.txt"
    ),
    ("swift/schema.cozo", "languages/swift/rules/schema.cozo"),
    ("swift/kinds.cozo", "languages/swift/rules/kinds.cozo"),
    (
        "swift/breakages.cozo",
        "languages/swift/rules/breakages.cozo"
    ),
    ("swift/breaking.txt", "languages/swift/rules/breaking.txt"),
    ("dart/schema.cozo", "languages/dart/rules/schema.cozo"),
    ("dart/kinds.cozo", "languages/dart/rules/kinds.cozo"),
    ("dart/breakages.cozo", "languages/dart/rules/breakages.cozo"),
    ("dart/breaking.txt", "languages/dart/rules/breaking.txt"),
];

/// Maps a rule key to its file under a checkout root: `shared/x` is `rules/shared/x`, and `<lang>/x` is
/// `languages/<lang>/rules/x`.
fn rule_path(rel: &str) -> PathBuf {
    match rel.split_once('/') {
        Some(("shared", file)) => Path::new("rules/shared").join(file),
        Some((lang, file)) => Path::new("languages").join(lang).join("rules").join(file),
        None => PathBuf::from(rel),
    }
}

impl RulesSource {
    /// Locates the rules: `$SUPER_AST_RULES_DIR` (a checkout root), else the checkout the binary runs from (`target/<profile>/super-ast` or an install next to `rules/` and `languages/`), else the embedded copy.
    pub fn locate() -> Self {
        if let Ok(d) = std::env::var("SUPER_AST_RULES_DIR") {
            return RulesSource::Dir(PathBuf::from(d));
        }
        if let Some(dir) = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(Path::to_path_buf))
        {
            for cand in [dir.clone(), dir.join("../..")] {
                if cand.join("rules/shared/schema.cozo").is_file() {
                    return RulesSource::Dir(cand);
                }
            }
        }
        RulesSource::Embedded
    }

    fn read(&self, rel: &str) -> Result<String> {
        match self {
            RulesSource::Dir(root) => Ok(fs::read_to_string(root.join(rule_path(rel)))?),
            RulesSource::Embedded => EMBEDDED
                .iter()
                .find(|(p, _)| *p == rel)
                .map(|(_, t)| t.to_string())
                .ok_or_else(|| anyhow!("no embedded rule file {rel} (unsupported language?)")),
        }
    }
}
