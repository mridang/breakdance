//! The intermediate record one rendered object becomes before it is turned into a dump node.

use super::*;

pub(super) fn last_name(path: &str) -> &str {
    path.rsplit('.').next().unwrap_or(path)
}
/// One object as the dump holds it.
#[derive(Default)]
pub(super) struct Item {
    pub(super) kind: &'static str,
    pub(super) labels: Vec<String>,
    pub(super) docs: Option<String>,
    pub(super) bases: Vec<String>,
    pub(super) params: Vec<RawParam>,
    pub(super) returns: Option<String>,
    pub(super) annotation: Option<String>,
    pub(super) value: Option<String>,
    pub(super) members: BTreeMap<String, Item>,
}
impl Item {
    pub(super) fn stub_module() -> Self {
        Item {
            kind: "module",
            ..Default::default()
        }
    }

    pub(super) fn to_value(&self, name: &str) -> Value {
        let opt = |v: &Option<String>| v.clone().map(Value::from).unwrap_or(Value::Null);
        let mut m = Map::new();
        m.insert("kind".into(), Value::from(self.kind));
        m.insert("name".into(), Value::from(name));
        if !self.labels.is_empty() {
            m.insert("labels".into(), Value::from(self.labels.clone()));
        }
        if let Some(d) = &self.docs {
            m.insert("docstring".into(), json!({ "value": d }));
        }
        match self.kind {
            "class" => {
                m.insert("bases".into(), Value::from(self.bases.clone()));
            }
            "function" => {
                let params = self
                    .params
                    .iter()
                    .map(|p| {
                        json!({
                            "name": p.name,
                            "kind": p.kind,
                            "annotation": opt(&p.ann),
                            "default": opt(&p.default),
                        })
                    })
                    .collect();
                m.insert("parameters".into(), Value::Array(params));
                m.insert("returns".into(), opt(&self.returns));
            }
            "attribute" => {
                m.insert("annotation".into(), opt(&self.annotation));
                m.insert("value".into(), opt(&self.value));
            }
            _ => {}
        }
        if !self.members.is_empty() {
            let members: Map<String, Value> = self
                .members
                .iter()
                .map(|(n, c)| (n.clone(), c.to_value(n)))
                .collect();
            m.insert("members".into(), Value::Object(members));
        }
        Value::Object(m)
    }
}
