//! `src/systems/affiliations.js`: the character sheet's guild rows. Each active membership's guild is found by its
//! name (a guild, a `Temple:<divine>` or an `Order:<order>`); unknown names are left out.

use serde_json::Value;

use dfo_society::guilds::{order_of, temple_of, GuildDef, GUILDS};

/// `guildForMembership(membership)`.
pub fn guild_for_membership(membership: &Value) -> Option<GuildDef> {
    let name = membership.get("guild").and_then(Value::as_str).filter(|n| !n.is_empty())?;
    if let Some(g) = GUILDS.iter().find(|g| g.name == name) {
        return Some(*g);
    }
    if let Some(d) = name.strip_prefix("Temple:") {
        return temple_of(d);
    }
    name.strip_prefix("Order:").and_then(order_of)
}

/// `affiliations(entity)`: one row per active membership whose guild is known, in the book's order. `row(membership,
/// guild)` builds the row (the faction's name, title, reputation, probation, what the Roll owes, the review's
/// warnings - each read by its own system).
pub fn affiliations<R>(active: &serde_json::Map<String, Value>, mut row: impl FnMut(&Value, &GuildDef) -> R) -> Vec<R> {
    active.values().filter_map(|m| guild_for_membership(m).map(|g| row(m, &g))).collect()
}
