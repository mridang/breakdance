//! The variants of an enum page: each `section.variant`, its tuple fields read from its heading,
//! and the struct fields of each `div.sub-variant` block.

use super::draft::Draft;
use super::node::{Node, Skip};
use super::scope::Scope;
use super::stripped::Stripped;
use super::text::Text;
use crate::model::{Kind, Symbol, Visibility};

/// The page's root, read for its variants.
pub(crate) struct VariantList<'a>(pub(crate) Node<'a>);

impl VariantList<'_> {
    const VARIANT: &'static str = "section.variant";
    const HEAD: &'static str = "h3.code-header";
    const SUB_BLOCK: &'static str = "div.sub-variant";
    const SUB_FIELD: &'static str = ".sub-variant-field code";

    /// The variants and their fields: a tuple variant's fields come before it.
    pub(crate) fn variants(&self, sc: &Scope<'_>, path: &str) -> Vec<Draft> {
        let mut out = vec![];
        for v in self.0.select(Self::VARIANT) {
            let vname = v
                .attr("id")
                .strip_prefix("variant.")
                .unwrap_or("")
                .to_string();
            let head = v
                .first(Self::HEAD)
                .map(|h| h.text(Skip::Chrome))
                .unwrap_or_default();
            let id = format!("{path}::{vname}");
            let mut s = Symbol::new(id.clone(), Kind::EnumCase, vname);
            s.parent = Some(path.to_string());
            s.visibility = Visibility::Public;
            s.docs = v.docblock();
            if let Some(i) = Text(&head).find_top(" = ") {
                s.value = Some(head[i + 3..].trim().to_string());
            }
            let mut draft = Draft::new(s);
            if let Some(open) = head.find('(')
                && let Some(close) = Text(&head).matching(open)
            {
                let mut positions = vec![];
                for (i, ty) in Text(&head[open + 1..close])
                    .split_top(',')
                    .iter()
                    .enumerate()
                {
                    if ty == "_" {
                        positions.push(i);
                        continue;
                    }
                    let mut f = Symbol::new(format!("{id}.{i}"), Kind::Field, i.to_string());
                    f.parent = Some(id.clone());
                    f.visibility = Visibility::Public;
                    f.ty = Some(sc.type_ref(ty));
                    out.push(Draft::new(f));
                }
                if !positions.is_empty() {
                    draft.extras.stripped = Stripped {
                        fields: true,
                        variants: false,
                        positions,
                    };
                }
            }
            out.push(draft);
        }
        self.sub_fields(sc, path, &mut out);
        out
    }

    /// The struct fields of each `div.sub-variant` block named `variant.<name>.fields`.
    fn sub_fields(&self, sc: &Scope<'_>, path: &str, out: &mut Vec<Draft>) {
        for block in self.0.select(Self::SUB_BLOCK) {
            let bid = block.attr("id");
            let Some(vname) = bid
                .strip_prefix("variant.")
                .and_then(|x| x.strip_suffix(".fields"))
            else {
                continue;
            };
            let id = format!("{path}::{vname}");
            for code in block.select(Self::SUB_FIELD) {
                let text = code.text(Skip::Chrome);
                if let Some((name, ty)) = Text(&text).split_colon() {
                    let mut f = Symbol::new(format!("{id}.{name}"), Kind::Field, name);
                    f.parent = Some(id.clone());
                    f.visibility = Visibility::Public;
                    f.ty = Some(sc.type_ref(&ty));
                    out.push(Draft::new(f));
                }
            }
        }
    }
}
