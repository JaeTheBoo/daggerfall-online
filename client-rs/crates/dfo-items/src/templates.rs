//! The item templates (`src/systems/item/itemTemplates.js`, `itemTemplatesData.js`, `itemLaw.js` lawTemplate and
//! templateGroups): Daggerfall's 288 rows and every row the client registers above them, as the client holds them once
//! its homes have loaded.
//!
//! `data/templates.json` is the JS registry written by `conformance/items.fixture.mjs` (its `templates.json`; the
//! conformance test fails until the two are the same file). It holds no ARENA2 data: the rows are DFU's
//! ItemTemplates.txt (`src/characters/itemTemplates.json`) and the port's own.

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::js;

/// The template table, as the conformance fixture writes it.
pub const TEMPLATES_JSON: &str = include_str!("../data/templates.json");

/// One template row. Names are the JS columns'.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Template {
    pub index: i64,
    pub name: Option<String>,
    pub base_weight: f64,
    pub hit_points: f64,
    pub capacity_or_target: Option<f64>,
    pub base_price: f64,
    pub enchantment_points: Option<f64>,
    pub rarity: Option<f64>,
    pub variants: Option<f64>,
    pub draw_order_or_effect: Option<f64>,
    pub is_blunt_weapon: Option<bool>,
    pub is_liquid: Option<bool>,
    pub is_one_handed: Option<bool>,
    pub is_ingredient: Option<bool>,
    pub world_texture_archive: Option<f64>,
    pub world_texture_record: Option<f64>,
    pub player_texture_archive: Option<f64>,
    pub player_texture_record: Option<f64>,
    pub has_no_encumbrance: Option<bool>,
    pub is_not_repairable: Option<bool>,
    /// A row of the port's own, above Daggerfall's 288.
    pub custom: Option<bool>,
    /// A row the item law also reads from its leaves (`lawLeafRows.js` LAW_ONLY).
    pub law_only: Option<bool>,
    /// The row says its kind stacks.
    pub stackable: Option<bool>,
    pub bound: Option<bool>,
    pub pack_only: Option<bool>,
    pub icon_dye: Option<f64>,
    pub kit_dye: Option<bool>,
}

impl Template {
    /// Whether the row says it is an ingredient.
    pub fn ingredient(&self) -> bool {
        self.is_ingredient == Some(true)
    }
    /// Whether the row says its kind stacks.
    pub fn stacks(&self) -> bool {
        self.stackable == Some(true)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Book {
    rows: Vec<Map<String, Value>>,
    groups: Map<String, Value>,
    custom_groups: Map<String, Value>,
    rri_patches: Vec<Map<String, Value>>,
}

/// Daggerfall's own table length: an index past it is the port's.
pub const CLASSIC_TEMPLATE_COUNT: i64 = 288;

/// Every template, with its groups.
#[derive(Clone, Debug)]
pub struct TemplateBook {
    rows: HashMap<i64, Template>,
    patched: HashMap<i64, Template>,
    /// `GROUP_TEMPLATE_INDICES`: each classic group's templates in enum order.
    pub groups: Vec<(String, Vec<i64>)>,
    custom_groups: HashMap<i64, String>,
    classic_groups: HashMap<i64, Vec<String>>,
}

fn int_list(v: &Value) -> Vec<i64> {
    v.as_array()
        .map(|a| a.iter().filter_map(Value::as_i64).collect())
        .unwrap_or_default()
}

fn row(m: Map<String, Value>) -> Result<Template, serde_json::Error> {
    serde_json::from_value(Value::Object(m))
}

impl TemplateBook {
    /// Reads a book from the fixture's JSON. `rri_patched`: Roleplay & Realism: Items' patches laid over the classic
    /// rows, as the mod's install does when it is on at boot (`registerTemplateOverrides`).
    pub fn from_json(text: &str, rri_patched: bool) -> Result<Self, serde_json::Error> {
        let book: Book = serde_json::from_str(text)?;
        let mut rows = HashMap::new();
        for m in &book.rows {
            let t = row(m.clone())?;
            rows.insert(t.index, t);
        }
        let mut patched = HashMap::new();
        if rri_patched {
            for p in &book.rri_patches {
                let Some(i) = p.get("index").and_then(Value::as_i64) else {
                    continue;
                };
                let Some(base) = book
                    .rows
                    .iter()
                    .find(|r| r.get("index").and_then(Value::as_i64) == Some(i))
                else {
                    continue;
                };
                let mut m = base.clone();
                for (k, v) in p {
                    m.insert(k.clone(), v.clone());
                }
                patched.insert(i, row(m)?);
            }
        }
        let groups: Vec<(String, Vec<i64>)> = book
            .groups
            .iter()
            .map(|(g, l)| (g.clone(), int_list(l)))
            .collect();
        let mut classic_groups: HashMap<i64, Vec<String>> = HashMap::new();
        for (g, list) in &groups {
            for &i in list {
                classic_groups.entry(i).or_default().push(g.clone());
            }
        }
        let custom_groups = book
            .custom_groups
            .iter()
            .flat_map(|(g, l)| int_list(l).into_iter().map(move |i| (i, g.clone())))
            .collect();
        Ok(TemplateBook {
            rows,
            patched,
            groups,
            custom_groups,
            classic_groups,
        })
    }

    /// The book the client runs with: the embedded table.
    pub fn embedded(rri_patched: bool) -> Self {
        // The embedded table is the fixture's own output, parsed by a test on every build.
        Self::from_json(TEMPLATES_JSON, rri_patched)
            .expect("data/templates.json is the fixture's template table")
    }

    /// `templateByIndex`: a patched row first, then the row. `-0` reads as `0`, a fraction as nothing.
    pub fn by_index(&self, i: f64) -> Option<&Template> {
        let i = js::index_of(i)?;
        self.patched.get(&i).or_else(|| self.rows.get(&i))
    }

    /// `templateByIndex` of a field that may not be a number.
    pub fn of(&self, i: Option<f64>) -> Option<&Template> {
        i.and_then(|i| self.by_index(i))
    }

    /// `lawTemplate`: the client registers every law row, so the same answer.
    pub fn law(&self, i: Option<f64>) -> Option<&Template> {
        self.of(i)
    }

    /// `leafRowStacks`: whether a row the law reads from its leaves says its kind stacks.
    pub fn leaf_row_stacks(&self, i: Option<f64>) -> bool {
        let Some(t) = i.and_then(js::index_of).and_then(|i| self.rows.get(&i)) else {
            return false;
        };
        t.law_only == Some(true) && (t.stacks() || t.ingredient())
    }

    /// `templateFor(group, j)`: the group's j-th template.
    pub fn template_for(&self, group: &str, j: usize) -> Option<&Template> {
        let (_, list) = self.groups.iter().find(|(g, _)| g == group)?;
        let i = *list.get(j)?;
        self.patched.get(&i).or_else(|| self.rows.get(&i))
    }

    /// `templateGroups(i)`: the groups a template may be minted in.
    pub fn template_groups(&self, i: i64) -> Vec<String> {
        if i < CLASSIC_TEMPLATE_COUNT {
            return self.classic_groups.get(&i).cloned().unwrap_or_default();
        }
        vec![self
            .custom_groups
            .get(&i)
            .cloned()
            .unwrap_or_else(|| "UselessItems2".into())]
    }

    /// Every row, unpatched, by index.
    pub fn rows(&self) -> impl Iterator<Item = &Template> {
        self.rows.values()
    }
}
