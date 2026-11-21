//! The halls a secret guild's member knows (`src/systems/guild/guildHallReveal.js`): a Thieves Guild or Dark
//! Brotherhood member finds the guild's halls marked on a town's map, from either book (a vampire keeps the mortal's
//! underworld ties).

use crate::guilds::{has_joined, GuildDef, MembershipStore, Memberships, GUILDS};

/// `REVEALING_GUILDS`: the Thieves Guild and the Dark Brotherhood.
pub const REVEALING_GUILDS: [GuildDef; 2] = [GUILDS[2], GUILDS[3]];

/// `revealingMemberships(entity)`: the book in use, with a revealing guild from the other book where this one has
/// none. `vampire` picks the book in use, as `activeMemberships` does.
pub fn revealing_memberships(store: &mut MembershipStore, vampire: bool) -> Memberships {
    let mut out = store.active(vampire).clone();
    for book in [&store.mortal, &store.vampire] {
        for g in &REVEALING_GUILDS {
            if !has_joined(&out, g) && has_joined(book, g) {
                if let Some(m) = book.get(&g.guild_group) {
                    out.insert(g.guild_group, m.clone());
                }
            }
        }
    }
    out
}

/// `revealGuildHallsOnMap(memberships, locationId, buildings, { factionName, discover })`: each hall of a guild
/// the character belongs to discovered by `discover(location, building, name)`; the count newly written.
/// `faction_of` reads a building's faction id; `faction_name` a guild's name ("unknown-guild" where it has none).
pub fn reveal_guild_halls_on_map<B>(
    memberships: Option<&Memberships>,
    location_id: Option<i64>,
    buildings: &[B],
    faction_of: impl Fn(&B) -> Option<i64>,
    faction_name: Option<&dyn Fn(i64) -> Option<String>>,
    discover: &mut dyn FnMut(i64, &B, &str) -> bool,
) -> usize {
    let (Some(memberships), Some(location)) = (memberships, location_id) else {
        return 0;
    };
    if buildings.is_empty() {
        return 0;
    }
    let mut written = 0;
    for g in &REVEALING_GUILDS {
        if !has_joined(memberships, g) {
            continue;
        }
        let name = faction_name
            .and_then(|f| f(g.faction_id))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "unknown-guild".to_string());
        for b in buildings {
            if faction_of(b) != Some(g.faction_id) {
                continue;
            }
            if discover(location, b, &name) {
                written += 1;
            }
        }
    }
    written
}
