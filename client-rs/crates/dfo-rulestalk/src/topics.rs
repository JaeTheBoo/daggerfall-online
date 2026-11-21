//! The topics list: the town's buildings grouped for "Where is" (townTalk.js `directoryByCategory`,
//! `localCategories`).

use dfo_rulesd::systems::topic_tree::{FOUND_KINDS, OPENED_SHOPS};
use dfo_society::talk::TOPIC_CATEGORIES;

/// A directory row (talkTopics.js buildBuildingDirectory's shape, the fields the talk reads).
#[derive(Clone, Debug, PartialEq)]
pub struct Building {
    pub name: String,
    pub building_type: i64,
    /// A found place's kind (merchantYards.js / portPlaces.js `yard`), else None.
    pub yard: Option<String>,
    pub building_key: u32,
    pub position: [f64; 3],
}

/// A group of the "Where is" list.
#[derive(Clone, Debug, PartialEq)]
pub struct Category {
    pub label: String,
    pub buildings: Vec<Building>,
}

/// townTalk.js `directoryByCategory`: DFU's groups, then the shops the port opened, then the found places; empty
/// groups dropped.
pub fn directory_by_category(directory: &[Building]) -> Vec<Category> {
    let by_type = |t: i64| directory.iter().filter(|b| b.building_type == t).cloned().collect::<Vec<_>>();
    let mut out: Vec<Category> =
        TOPIC_CATEGORIES.iter().map(|(t, c)| Category { label: (*c).into(), buildings: by_type(*t) }).collect();
    out.extend(OPENED_SHOPS.iter().map(|(t, g)| Category { label: (*g).into(), buildings: by_type(i64::from(*t)) }));
    out.extend(FOUND_KINDS.iter().map(|(k, g)| Category {
        label: (*g).into(),
        buildings: directory.iter().filter(|b| b.yard.as_deref() == Some(*k)).cloned().collect(),
    }));
    out.retain(|c| !c.buildings.is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(name: &str, t: i64, yard: Option<&str>) -> Building {
        Building {
            name: name.into(),
            building_type: t,
            yard: yard.map(Into::into),
            building_key: 0,
            position: [0.0; 3],
        }
    }

    #[test]
    fn groups_in_the_js_order_and_empty_ones_drop() {
        let dir = [
            b("The Dock", 99, Some("docks")),
            b("Inn", 15, None),
            b("Alchemy", 0, None),
            b("Stable", 99, Some("stable")),
        ];
        let labels: Vec<_> = directory_by_category(&dir).into_iter().map(|c| c.label).collect();
        assert_eq!(labels, ["Alchemists", "Taverns", "Stables", "Docks"]);
    }
}
