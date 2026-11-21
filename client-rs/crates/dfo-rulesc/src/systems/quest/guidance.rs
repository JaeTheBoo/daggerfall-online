//! src/systems/quest/questGuidance.js: the quest guidance tiers, the Exact tier's marks in a dungeon and the compass's pick, and
//! the Town tier's buildings.
//!
//! The skin and the pref are the host's: [`guidance_tier`] takes them.
//!
//! Full paths of the JS this module ports: `src/systems/quest/questGuidance.js`.

use serde_json::Value;

use crate::js::{jsmath, to_number, to_uint32, truthy, value_to_string};

/// `GUIDANCE_PREF`: the prefs key.
pub const GUIDANCE_PREF: &str = "questGuidance";
/// `GUIDANCE_TIERS`, least first.
pub const GUIDANCE_TIERS: [&str; 3] = ["journal", "town", "exact"];

/// `guidanceTier()`: 'town' or 'exact' only on the enhanced skin when the pref asks; 'journal' otherwise.
pub fn guidance_tier(enhanced: bool, pref: Option<&Value>) -> &'static str {
    match pref.filter(|_| enhanced).and_then(Value::as_str) {
        Some("exact") => "exact",
        Some("town") => "town",
        _ => "journal",
    }
}

/// `townTierOn()`.
pub fn town_tier_on(enhanced: bool, pref: Option<&Value>) -> bool {
    guidance_tier(enhanced, pref) != "journal"
}

fn nullish(v: Option<&Value>) -> Option<&Value> {
    v.filter(|v| !v.is_null())
}

fn is_true(v: &Value, k: &str) -> bool {
    v.get(k) == Some(&Value::Bool(true))
}

/// `questEnded(b)`: the behaviour's quest (else its resource's) complete, tombstoned or set aside.
pub fn quest_ended(b: Option<&Value>) -> bool {
    let q = b.and_then(|b| nullish(b.get("targetQuest")).or_else(|| nullish(b.pointer("/targetResource/parentQuest"))));
    q.is_some_and(|q| {
        truthy(Some(q))
            && (is_true(q, "questComplete") || is_true(q, "questTombstoned") || nullish(q.get("shelvedAt")).is_some())
    })
}

/// A quest's mark: its place, its name, and whether its quest is the one followed.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestMark {
    pub at: [f64; 3],
    pub name: String,
    pub followed: bool,
}

/// `dungeonQuestMarks`'s readers.
pub struct MarkReaders<'a> {
    /// The stand's box (`{ min, max }`), activate's own.
    pub box_of: &'a dyn Fn(&Value) -> Option<Value>,
    /// The tracker's followed quest id.
    pub followed_id: Option<&'a str>,
    pub item_name: &'a dyn Fn(&Value, &Value) -> Option<String>,
    pub foe_name: &'a dyn Fn(&Value) -> Option<String>,
    /// A foe's behaviour (default its `questBehaviour`).
    pub behaviour_of: &'a dyn Fn(&Value) -> Option<Value>,
}

/// `a || b`: a truthy value's string, else none.
fn or_name(v: Option<&Value>) -> Option<String> {
    v.filter(|v| truthy(Some(v))).map(value_to_string)
}

/// `dungeonQuestMarks({ stands, foes, people, ... })`: the Exact tier's marks in a dungeon: each quest stand that
/// stands and is not hidden, each live foe a quest spawned, and each of the dungeon's people a quest has taken.
pub fn dungeon_quest_marks(stands: &[Value], foes: &[Value], people: &[Value], r: &MarkReaders) -> Vec<QuestMark> {
    let followed = |uid: Option<&Value>| {
        r.followed_id.is_some() && nullish(uid).is_some_and(|u| Some(value_to_string(u).as_str()) == r.followed_id)
    };
    let mut out = Vec::new();
    for s in stands {
        let behaviour = s.get("behaviour");
        let Some(res) = nullish(s.pointer("/behaviour/targetResource")).filter(|r| truthy(Some(r))) else { continue };
        if !truthy(s.get("active")) || truthy(s.get("dead")) || is_true(res, "isHidden") || quest_ended(behaviour) {
            continue;
        }
        let Some(b) = (r.box_of)(s) else { continue };
        let (Some(min), Some(max)) =
            (b.get("min").filter(|v| truthy(Some(v))), b.get("max").filter(|v| truthy(Some(v))))
        else {
            continue;
        };
        let n = |v: &Value, i: usize| to_number(v.get(i));
        let at = [(n(min, 0) + n(max, 0)) / 2.0, n(min, 1), (n(min, 2) + n(max, 2)) / 2.0];
        let name = if is_true(res, "isPerson") {
            or_name(res.get("displayName")).unwrap_or_else(|| "Someone".into())
        } else {
            (r.item_name)(s, res).filter(|n| !n.is_empty()).unwrap_or_else(|| "Quest item".into())
        };
        out.push(QuestMark { at, name, followed: followed(behaviour.and_then(|b| b.get("questUID"))) });
    }
    for f in foes {
        let b = if truthy(Some(f)) { (r.behaviour_of)(f) } else { None };
        let Some(b) = b.filter(|b| truthy(Some(b))) else { continue };
        let Some(feet) = f.pointer("/ai/feet").filter(|v| truthy(Some(v))) else { continue };
        if truthy(f.get("dead"))
            || b.pointer("/targetResource/isHidden") == Some(&Value::Bool(true))
            || quest_ended(Some(&b))
        {
            continue;
        }
        let name = or_name(b.pointer("/targetResource/displayName"))
            .or_else(|| (r.foe_name)(f).filter(|n| !n.is_empty()))
            .unwrap_or_else(|| "Quest foe".into());
        let at = [0, 1, 2].map(|i| to_number(feet.get(i)));
        out.push(QuestMark { at, name, followed: followed(b.get("questUID")) });
    }
    for p in people {
        let b = p.get("questBehaviour");
        let Some(res) = b.and_then(|b| nullish(b.get("targetResource"))).filter(|r| truthy(Some(r))) else { continue };
        if p.get("active") == Some(&Value::Bool(false))
            || is_true(res, "isHidden")
            || is_true(res, "isDestroyed")
            || quest_ended(b)
        {
            continue;
        }
        let xyz: Vec<f64> = ["x", "y", "z"].iter().filter_map(|k| p.get(*k).and_then(Value::as_f64)).collect();
        if xyz.len() != 3 {
            continue;
        }
        let name = or_name(res.get("displayName")).unwrap_or_else(|| "Someone".into());
        out.push(QuestMark {
            at: [xyz[0], xyz[1], xyz[2]],
            name,
            followed: followed(b.and_then(|b| b.get("questUID"))),
        });
    }
    out
}

/// `questCompassPick(marks, feet)`: the followed quest's nearest mark to `feet`, else the nearest of all; its [x, z].
pub fn quest_compass_pick(marks: &[QuestMark], feet: Option<[f64; 3]>) -> Option<[f64; 2]> {
    let feet = feet?;
    let mut best: Option<&QuestMark> = None;
    let mut best_d = f64::INFINITY;
    for pass in [true, false] {
        for q in marks {
            if pass && !q.followed {
                continue;
            }
            let d = jsmath::hypot3(q.at[0] - feet[0], q.at[1] - feet[1], q.at[2] - feet[2]);
            if d < best_d {
                best_d = d;
                best = Some(q);
            }
        }
        if best.is_some() {
            break;
        }
    }
    best.map(|b| [b.at[0], b.at[2]])
}

/// A building the Town tier marks.
#[derive(Clone, Debug, PartialEq)]
pub struct TownBuilding {
    /// The entry's own key value.
    pub building_key: Value,
    pub followed: bool,
}

/// `townQuestBuildings(views, mapId, followedId)`: each building a quest view's target names in the town of
/// `map_id`, once by key, the followed quest's said.
pub fn town_quest_buildings(views: &[Value], map_id: Option<&Value>, followed_id: Option<&str>) -> Vec<TownBuilding> {
    let id = map_id.map_or(f64::NAN, |v| to_number(Some(v)));
    if !id.is_finite() {
        return vec![];
    }
    let here = to_uint32(id);
    let mut out: Vec<TownBuilding> = Vec::new();
    for v in views {
        let Some(b) = v.pointer("/target/building").filter(|b| truthy(Some(b))) else { continue };
        let key = b.get("buildingKey").cloned().unwrap_or(Value::Null);
        let k = to_number(Some(&key));
        if k.is_nan() || k <= 0.0 || to_uint32(to_number(b.get("mapId"))) != here {
            continue;
        }
        let followed = followed_id.is_some_and(|f| nullish(v.get("id")).is_some_and(|i| value_to_string(i) == f));
        match out.iter_mut().find(|t| crate::js::strict_eq(Some(&t.building_key), Some(&key))) {
            Some(t) => t.followed = followed || t.followed,
            None => out.push(TownBuilding { building_key: key, followed }),
        }
    }
    out
}

/// `townBuildingLocal(summary, side)`: a building summary's place in its location's own frame, [x, z].
pub fn town_building_local(summary: &Value, side: f64) -> Option<[f64; 2]> {
    let p = summary.get("position").filter(|p| truthy(Some(p)))?;
    let block = |k: &str| nullish(summary.get(k)).map_or(0.0, |v| to_number(Some(v)));
    Some([block("blockX") * side + to_number(p.get(0)), block("blockY") * side + to_number(p.get(2))])
}
