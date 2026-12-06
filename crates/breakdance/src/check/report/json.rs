//! JSON rendering of findings across snapshots.

use super::Finding;
use serde::Serialize;

/// One snapshot's result, tagged with the file it came from.
#[derive(Debug, Clone, Serialize)]
pub struct Tagged<'a> {
    pub snapshot: &'a str,
    #[serde(flatten)]
    pub finding: &'a Finding,
}

/// Renders the findings of several snapshots as one JSON array.
pub fn json(results: &[(String, Vec<Finding>)]) -> String {
    let tagged: Vec<Tagged> = results
        .iter()
        .flat_map(|(snapshot, fs)| fs.iter().map(move |finding| Tagged { snapshot, finding }))
        .collect();
    serde_json::to_string_pretty(&tagged).expect("findings serialise")
}
