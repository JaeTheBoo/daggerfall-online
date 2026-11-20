//! The Standing page's every-organization list (`src/systems/faction/factionStanding.js`): each group's factions
//! and the character's reputation with each, the guilds the character belongs to left out (they show under Guilds
//! with a rank). The faction records come from FACTION.TXT through dfo-assets; nothing here changes a reputation.

use crate::guild_words::Words;
use crate::guilds::{DIVINES, GUILDS, ORDERS};
use crate::root_collation::root_compare;

/// FACTION.TXT's types the groups read (`FACTION_TYPES`).
pub const FACTION_TYPE_DAEDRA: i64 = 0;
pub const FACTION_TYPE_VAMPIRE_CLAN: i64 = 6;
pub const FACTION_TYPE_PROVINCE: i64 = 7;
pub const FACTION_TYPE_WITCHES_COVEN: i64 = 8;
/// FACTION.TXT's placeholder ruler a random noble quest stands in for: no kingdom (`RANDOM_RULER`).
pub const RANDOM_RULER: i64 = 852;

/// How a group finds its factions: fixed ids in their own order, or every faction of a type by name.
#[derive(Clone, Debug, PartialEq)]
pub enum GroupSource {
    Ids(Vec<i64>),
    Type(i64),
}

/// One group of the page (`ORG_STANDING_GROUPS`).
#[derive(Clone, Debug, PartialEq)]
pub struct StandingGroup {
    pub id: &'static str,
    pub title: &'static str,
    pub source: GroupSource,
}

/// The groups, in the page's order.
pub fn org_standing_groups() -> Vec<StandingGroup> {
    let ids = |v: &[(&str, i64)]| GroupSource::Ids(v.iter().map(|(_, id)| *id).collect());
    vec![
        StandingGroup {
            id: "guilds",
            title: "Guilds",
            source: GroupSource::Ids(GUILDS.iter().map(|g| g.faction_id).collect()),
        },
        StandingGroup { id: "temples", title: "Temples", source: ids(&DIVINES) },
        StandingGroup { id: "orders", title: "Knightly orders", source: ids(&ORDERS) },
        StandingGroup { id: "kingdoms", title: "Kingdoms", source: GroupSource::Type(FACTION_TYPE_PROVINCE) },
        StandingGroup { id: "covens", title: "Witches' covens", source: GroupSource::Type(FACTION_TYPE_WITCHES_COVEN) },
        StandingGroup { id: "clans", title: "Vampire clans", source: GroupSource::Type(FACTION_TYPE_VAMPIRE_CLAN) },
        StandingGroup { id: "daedra", title: "Daedric Princes", source: GroupSource::Type(FACTION_TYPE_DAEDRA) },
    ]
}

/// A faction of the character's store as the page reads it. `name` is `String(f.name)`.
#[derive(Clone, Debug, PartialEq)]
pub struct StandingFaction {
    pub id: i64,
    pub faction_type: i64,
    pub name: String,
}

/// One row: the faction, its name in the player's language, the character's reputation.
#[derive(Clone, Debug, PartialEq)]
pub struct StandingRow {
    pub faction_id: i64,
    pub name: String,
    pub rep: f64,
}

/// One group with rows.
#[derive(Clone, Debug, PartialEq)]
pub struct StandingRows {
    pub id: &'static str,
    pub title: &'static str,
    pub rows: Vec<StandingRow>,
}

/// `standingGroups(entity)`. `factions` is the store's dictionary in its order (None for no store); `members` the
/// faction ids of the character's memberships (`affiliations`); `rep` the store's `getReputation`.
pub fn standing_groups(
    factions: Option<&[StandingFaction]>,
    members: &[i64],
    rep: &dyn Fn(i64) -> f64,
    words: &dyn Words,
) -> Vec<StandingRows> {
    let Some(dict) = factions else {
        return Vec::new();
    };
    let get = |id: i64| dict.iter().find(|f| f.id == id);
    let mut out = Vec::new();
    for g in org_standing_groups() {
        let ids: Vec<i64> = match &g.source {
            GroupSource::Ids(ids) => ids.clone(),
            GroupSource::Type(t) => {
                let mut of: Vec<&StandingFaction> =
                    dict.iter().filter(|f| f.faction_type == *t && f.id != RANDOM_RULER).collect();
                // a stable sort, as Array.prototype.sort is: equal names keep the store's order
                of.sort_by(|a, b| root_compare(&a.name, &b.name));
                of.iter().map(|f| f.id).collect()
            }
        };
        let mut rows = Vec::new();
        for id in ids {
            let Some(f) = get(id) else { continue };
            if members.contains(&id) {
                continue;
            }
            rows.push(StandingRow {
                faction_id: id,
                name: words.faction_name(id).unwrap_or_else(|| f.name.clone()),
                rep: rep(id),
            });
        }
        if !rows.is_empty() {
            out.push(StandingRows { id: g.id, title: g.title, rows });
        }
    }
    out
}
