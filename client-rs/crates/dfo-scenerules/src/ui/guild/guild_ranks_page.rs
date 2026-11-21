//! The guild ranks page's save (`src/ui/guild/guildRanksPage.js` `guildPowersChanged`): of the powers grid the
//! officers edited, only the powers that differ from a guild of `n` ranks' defaults are sent. The guild law is
//! dfo-society's.

use dfo_society::guild_law::{guild_powers_of, GUILD_POWERS_EDITABLE};
use serde_json::{Map, Value};

/// `guildPowersChanged(grid, n)`: each editable power whose ranks (above the guildmaster, below `n`) are not its
/// default's, as the ranks the grid holds.
pub fn guild_powers_changed(grid: &Value, n: i64) -> Map<String, Value> {
    let def = guild_powers_of(&Value::Null, n);
    let mut out = Map::new();
    for p in GUILD_POWERS_EDITABLE {
        let mine: Vec<Value> = grid
            .get(p)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|r| r.as_f64().is_some_and(|x| x > 0.0 && x < n as f64))
            .cloned()
            .collect();
        let d: Vec<f64> = def
            .iter()
            .find(|(k, _)| *k == p)
            .map_or(Vec::new(), |(_, r)| r.iter().filter(|&&r| r > 0).map(|&r| r as f64).collect());
        let same = mine.len() == d.len() && mine.iter().zip(&d).all(|(a, b)| a.as_f64() == Some(*b));
        if !same {
            out.insert(p.to_string(), Value::Array(mine));
        }
    }
    out
}
