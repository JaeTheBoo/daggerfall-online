//! `src/systems/sea/seaVaults.js`: the day's sea vaults. Each day picks ruined isles in the Deep Aether and the Abyss, off a
//! hash of the day, spaced apart, in the waters the legends haunt.
//!
//! The isles are the host's (dfo-terrain `isle_of_cell` and src/world/ethericSea.js `isleName`): `ruin_of(cx, cy)` answers a
//! cell's ruin, if it holds one. The JS keeps the last few days' picks; the host may cache them.

use crate::js::{jsmath, to_int32};
use crate::systems::naval::ether_ships::{
    ether_hash, haunt_spread, ABYSS_HAUNT_LEAGUES, BANDS, LEAGUE_PX, VEILHAVEN_PY, VEIL_X,
};
use dfo_arena::wild::ether::ether_band_index;
use dfo_arena::wild::halls::mulberry32;

/// How many vaults each band holds a day (`SEA_VAULTS`).
pub const SEA_VAULTS: [(&str, usize); 2] = [("deep", 4), ("abyss", 3)];
pub const SEA_VAULT_SALT: i32 = 24231;
pub const SEA_VAULT_SPACING_CELLS: i32 = 6;
pub const SEA_VAULT_SEARCH_CELLS: i32 = 10;
pub const SEA_VAULT_TRIES: i32 = 8;

/// A ruined isle: its pixel and name.
#[derive(Clone, Debug, PartialEq)]
pub struct Ruin {
    pub px: f64,
    pub py: f64,
    pub name: String,
}

/// A day's vault.
#[derive(Clone, Debug, PartialEq)]
pub struct SeaVault {
    /// src/net/wire.js `seaVaultKey`.
    pub key: String,
    pub cx: i32,
    pub cy: i32,
    pub x: f64,
    pub y: f64,
    pub band: &'static str,
    /// The band's ring: 3 for the Deep Aether, 4 for the Abyss.
    pub ring: usize,
    pub name: String,
}

/// A band's vault waters (`vaultWaters`): (x0, x1, y0, y1).
pub fn vault_waters(band: &str) -> Option<(f64, f64, f64, f64)> {
    let i = BANDS.iter().position(|b| b.0 == band)?;
    let from = BANDS[i].1;
    let to = BANDS.get(i + 1).map_or(from + ABYSS_HAUNT_LEAGUES, |b| b.1);
    // HAUNT_SPREAD, the Deep's for a band without one.
    let spread = if band == "shallows" { haunt_spread("deep") } else { haunt_spread(band) };
    Some((
        jsmath::ceil(VEIL_X - to * LEAGUE_PX),
        jsmath::floor(VEIL_X - from * LEAGUE_PX),
        VEILHAVEN_PY - spread,
        VEILHAVEN_PY + spread,
    ))
}

fn cell_of(x: f64, y: f64) -> (i32, i32) {
    (jsmath::floor((x - 64.0) / 10.0) as i32, jsmath::floor((y + 7680.0) / 10.0) as i32)
}

fn nearest_ruin(
    sx: i32,
    sy: i32,
    band: &'static str,
    taken: &[SeaVault],
    ruin_of: &dyn Fn(i32, i32) -> Option<Ruin>,
) -> Option<SeaVault> {
    for ring in 0..=SEA_VAULT_SEARCH_CELLS {
        for cy in sy - ring..=sy + ring {
            for cx in sx - ring..=sx + ring {
                if (cx - sx).abs().max((cy - sy).abs()) != ring {
                    continue;
                }
                let Some(isle) = ruin_of(cx, cy) else { continue };
                if BANDS[ether_band_index(isle.px)].0 != band {
                    continue;
                }
                if taken.iter().any(|t| (t.cx - cx).abs().max((t.cy - cy).abs()) < SEA_VAULT_SPACING_CELLS) {
                    continue;
                }
                return Some(SeaVault {
                    key: format!("e{cx},{cy}"),
                    cx,
                    cy,
                    x: isle.px,
                    y: isle.py,
                    band,
                    ring: 0,
                    name: isle.name,
                });
            }
        }
    }
    None
}

/// The day's vaults (`seaVaultPicks`): each band's slots, a few tries each, the nearest free ruin to a hashed point.
pub fn sea_vault_picks(day: f64, ruin_of: &dyn Fn(i32, i32) -> Option<Ruin>) -> Vec<SeaVault> {
    let d = to_int32(day.trunc());
    let mut out: Vec<SeaVault> = Vec::new();
    for (band, slots) in SEA_VAULTS {
        let bi = BANDS.iter().position(|b| b.0 == band).unwrap_or(0);
        let Some((x0, x1, y0, y1)) = vault_waters(band) else { continue };
        for slot in 0..slots {
            for try_n in 0..SEA_VAULT_TRIES {
                let mut r = mulberry32(ether_hash(&[SEA_VAULT_SALT, d, bi as i32, slot as i32, try_n]));
                let (sx, sy) = cell_of(x0 + r() * (x1 - x0), y0 + r() * (y1 - y0));
                if let Some(v) = nearest_ruin(sx, sy, band, &out, ruin_of) {
                    out.push(SeaVault { ring: bi + 1, ..v });
                    break;
                }
            }
        }
    }
    out
}
