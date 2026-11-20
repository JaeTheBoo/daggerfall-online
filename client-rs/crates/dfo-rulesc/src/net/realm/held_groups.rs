//! The held groups (`src/net/realm/heldGroups.js` with `src/net/realm/ownedFields.js`'s `OWN_HELD_GROUPS`): the field groups the relay
//! says the server holds for a character (`hg` on its frames), and the page fields and standing that follow.

use serde_json::{json, Value};

use super::save_owners::Owners;

/// `OWN_HELD_GROUPS`: each group and the save fields it holds, in their order.
pub const OWN_HELD_GROUPS: [(&str, &[&str]); 4] = [
    ("fleet", &["yardShips", "yardCargo"]),
    ("guilds", &["guildMemberships", "factionRep"]),
    ("law", &["legalRep"]),
    ("standing", &[]),
];

impl Owners {
    /// `holdGroups`: hold the groups named (others dropped), their page fields, and every faction's standing when
    /// both the guilds and the standing are held.
    pub fn hold_groups(&mut self, names: Option<&Value>) {
        self.groups.clear();
        for g in names.and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            if OWN_HELD_GROUPS.iter().any(|(k, _)| *k == g) && !self.groups.iter().any(|h| h == g) {
                self.groups.push(g.to_owned());
            }
        }
        let fields: Vec<&str> = self
            .groups
            .iter()
            .flat_map(|g| OWN_HELD_GROUPS.iter().find(|(k, _)| k == g).map_or(&[][..], |(_, f)| *f).iter().copied())
            .collect();
        self.hold_page_fields(Some(&json!(fields)));
        self.standing_held = self.group_held("guilds") && self.group_held("standing");
    }

    /// `groupHeld`.
    pub fn group_held(&self, g: &str) -> bool {
        self.groups.iter().any(|h| h == g)
    }

    /// `groupsSaid`: `{ hg }` while any group is held, else `{}`.
    pub fn groups_said(&self) -> Value {
        if self.groups.is_empty() {
            json!({})
        } else {
            json!({ "hg": self.groups })
        }
    }

    /// `groupsHeard`: a frame's `hg`.
    pub fn groups_heard(&mut self, f: Option<&Value>) {
        self.hold_groups(f.and_then(|f| f.get("hg")));
    }
}
