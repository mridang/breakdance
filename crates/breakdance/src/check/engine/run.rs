//! Runs the two leak queries over a loaded snapshot and turns the rows into findings.

use super::load::load;
use crate::check::policy::Policy;
use crate::check::report::{Finding, Locator, RULE_DEPENDENCY, RULE_INTERNAL};
use crate::check::schema;
use crate::ir::taxonomy::Code;
use crate::model::Snapshot;
use crate::store::db;
use anyhow::Result;

const PATH_SEPARATOR: char = '\u{1f}';

/// Findings for one snapshot under a policy; `all_reaching` gives the raw closure. Each finding
/// is placed where its public symbol, or that symbol's nearest located ancestor, is declared.
pub fn check(snapshot: &Snapshot, policy: &Policy, all_reaching: bool) -> Result<Vec<Finding>> {
    let conn = load(snapshot, policy)?;
    let rows = db::fetch(&conn, &schema::paths(all_reaching), |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, Option<String>>(4)?,
            r.get::<_, Option<String>>(5)?,
        ))
    })?;
    let locator = Locator::new(snapshot);
    let mut findings = Vec::new();
    for (seed, node, rule, path, text, origin) in rows {
        let path: Vec<String> = path
            .split(PATH_SEPARATOR)
            .map(|p| p.strip_prefix("ext:").unwrap_or(p).to_string())
            .collect();
        let exposed = text.unwrap_or_else(|| node.clone());
        let code = if rule == "dependency_leak" {
            Code::DependencyExposed
        } else {
            Code::InternalExposed
        };
        let facts = locator.facts(&seed, code, &exposed, &snapshot.package);
        let finding = if rule == "dependency_leak" {
            let id = (!node.starts_with("ext:")).then_some(node.as_str());
            Finding {
                rule: RULE_DEPENDENCY.into(),
                symbol: seed,
                hint: Some(Policy::allow_hint(id, &exposed)),
                exposed,
                origin: origin.unwrap_or_else(|| "external".into()),
                path,
                file: None,
                line: None,
                facts,
            }
        } else {
            Finding {
                rule: RULE_INTERNAL.into(),
                symbol: seed,
                exposed,
                origin: "internal".into(),
                path,
                hint: None,
                file: None,
                line: None,
                facts,
            }
        };
        findings.push(finding.located_by(&locator));
    }
    Ok(findings)
}
