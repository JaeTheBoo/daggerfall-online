//! The atlas's host (src/scenes/atlasHost.js): the places' block bundles, and the check that runs over every place a
//! slice at a time and reports the block references that serve nothing and the property rows that name nothing.
//! The atlas itself (src/world/atlas/atlas.js) is not ported: the host keeps the check's bounds and says its report.

use serde_json::Value;

// shortcut: the check's bounds wait on the atlas's port (UNPORTED); read them when the check runs here.
/// Places read a slice, the slice's budget (ms), places read a run, and problems named in a report.
#[allow(dead_code)]
pub const ATLAS_SLICE: usize = 500;
#[allow(dead_code)]
pub const ATLAS_SLICE_MS: f64 = 8.0;
#[allow(dead_code)]
pub const ATLAS_RUN: usize = 25;
pub const ATLAS_SAID: usize = 8;

pub const SCREEN: &str = "atlas";

pub const UNPORTED: &[(&str, &str)] = &[
    ("atlas", "src/world/atlas/atlas.js:createAtlas, fillAtlas (the places' block bundles)"),
    ("atlas", "src/net/homeListingLaw.js:homeListingsUnplaced (a property row that names nothing)"),
];

#[derive(Default)]
pub struct AtlasHost {
    /// The last check's report (`{ checked, unlocated, problems, unplaced }`), once one ran.
    pub report: Option<Value>,
}

impl AtlasHost {
    /// The report's warnings, as the JS logs them: the block references that serve nothing, then the property rows.
    pub fn warnings(report: &Value) -> Vec<String> {
        let rows = |k: &str| report.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
        let s = |v: &Value, k: &str| v.get(k).map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_string));
        let mut out = Vec::new();
        let problems = rows("problems");
        if !problems.is_empty() {
            let named: Vec<String> = problems
                .iter()
                .take(ATLAS_SAID)
                .map(|q| {
                    let (n, part, place) = (s(q, "name"), s(q, "part"), s(q, "place"));
                    format!(
                        "{} ({} of place {})",
                        n.unwrap_or_default(),
                        part.unwrap_or_default(),
                        place.unwrap_or_default()
                    )
                })
                .collect();
            out.push(format!("[atlas] {} block reference(s) serve nothing: {}", problems.len(), named.join(", ")));
        }
        let unplaced = rows("unplaced");
        if !unplaced.is_empty() {
            let named: Vec<String> = unplaced
                .iter()
                .take(ATLAS_SAID)
                .map(|u| {
                    let map = u.get("row").and_then(|r| s(r, "map")).unwrap_or_default();
                    format!("{map} ({})", s(u, "why").unwrap_or_default())
                })
                .collect();
            out.push(format!("[atlas] {} property row(s) name nothing: {}", unplaced.len(), named.join(", ")));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_report_names_its_problems() {
        let r = json!({ "problems": [{ "name": "B1", "part": "rmb", "place": 7 }], "unplaced": [] });
        assert_eq!(AtlasHost::warnings(&r), vec!["[atlas] 1 block reference(s) serve nothing: B1 (rmb of place 7)"]);
        assert!(AtlasHost::warnings(&json!({})).is_empty());
    }
}
