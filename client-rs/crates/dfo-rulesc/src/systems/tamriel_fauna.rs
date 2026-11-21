//! `src/systems/tamrielFauna.js`: the fauna past the Bay. Each biome has three encounter tables (the town at night, the
//! wild by day, the wild by night) of twenty mobile ids, drawn from its roster by a hash of the biome and the slot.
//!
//! The rosters, the stand-ins and the levels as the game loads them are `tamriel_fauna.json`, which the conformance part
//! `b_tamriel_fauna.mjs` writes from the JS. Left out: `faunaBandAt` and `bandGroundPastBay` read the land
//! (`tamrielBiomeAt`, the trace, the places), which no crate ports yet, so the host hands the biome's key and the
//! land's answers in (`band_ground_past_bay`); `installTamrielFauna` is the encounter door's wiring.

use std::sync::OnceLock;

use serde_json::Value;

use crate::js::units;

/// The first biome table's index.
pub const BIOME_TABLE_BASE: i64 = 100;
/// A table's slots.
pub const SLOTS: usize = 20;
/// A monster stands in a slot this many levels either side of the slot's own (slot i: level i + 1).
pub const SLOT_REACH: f64 = 4.0;
/// The people (class enemies) stand from this slot up.
pub const CLASS_FROM: usize = 3;
/// The window's slots: no one creature stands more than `WINDOW_MAX` times in any `WINDOW_SLOTS` slots running.
pub const WINDOW_SLOTS: usize = 6;
/// The window's most.
pub const WINDOW_MAX: usize = 2;

/// How much a rarity weighs in a slot's draw (`RARITY`): C common, U uncommon, R rare, V very rare.
pub fn rarity(r: char) -> f64 {
    match r {
        'C' => 4.0,
        'U' => 2.0,
        'R' => 1.0,
        'V' => 0.5,
        _ => f64::NAN,
    }
}

/// A roster entry as the JS writes it: a mobile id, its rarity, and (when the entry names one) the classic creature
/// that stands in for a Daggerfall Enemy Expansion one (`Some(None)`: left out without the mod).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RosterEntry {
    /// The mobile id.
    pub id: i64,
    /// C, U, R or V.
    pub rarity: char,
    /// The entry's own stand-in: `None` uses the shared table, `Some(None)` leaves it out.
    pub own: Option<Option<i64>>,
}

/// A loaded roster's entry: a mobile id and its rarity.
pub type Entry = (i64, char);

/// The JS's tables, read once.
struct Data {
    biomes: Vec<(String, String)>,
    raw: Value,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        let raw: Value = serde_json::from_str(include_str!("tamriel_fauna.json")).unwrap_or(Value::Null);
        let biomes = raw["biomes"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|b| (b[0].as_str().unwrap_or("").to_string(), b[1].as_str().unwrap_or("").to_string()))
                    .collect()
            })
            .unwrap_or_default();
        Data { biomes, raw }
    })
}

/// Reads a roster as the JS writes it (`[id, rarity, own?]`).
pub fn read_entries(v: &Value) -> Vec<RosterEntry> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|e| RosterEntry {
                    id: e[0].as_i64().unwrap_or(0),
                    rarity: e[1].as_str().and_then(|s| s.chars().next()).unwrap_or('?'),
                    own: e.as_array().filter(|x| x.len() > 2).map(|x| x[2].as_i64()),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The biomes' keys and provinces, in their table order.
pub fn biomes() -> &'static [(String, String)] {
    &data().biomes
}

/// A biome's wild roster, by day (`night` false) or night.
pub fn roster(key: &str, night: bool) -> Vec<RosterEntry> {
    read_entries(&data().raw["rosters"][key][if night { "night" } else { "day" }])
}

/// A province's town-at-night roster.
pub fn town_roster(province: &str) -> Vec<RosterEntry> {
    read_entries(&data().raw["town"][province])
}

/// Whether an id is Daggerfall Enemy Expansion's.
pub fn is_dex_id(id: i64) -> bool {
    id >= 256
}

/// A mobile's level for the table's order as the game loaded it: Daggerfall's, or as Daggerfall Enemy Expansion (and
/// MUDEX beside it) edits it; None for a class enemy.
pub fn fauna_level_in(id: i64, dex: bool, mudex: bool) -> Option<f64> {
    let l = &data().raw["levels"][id.to_string()];
    l[if !dex {
        0
    } else if mudex {
        2
    } else {
        1
    }]
    .as_f64()
}

/// Daggerfall's own level of a mobile.
pub fn fauna_level(id: i64) -> Option<f64> {
    fauna_level_in(id, false, false)
}

/// Whether a mobile is aquatic (MobileBehaviour.Aquatic).
pub fn is_aquatic(id: i64) -> bool {
    data().raw["aquatic"].as_array().is_some_and(|a| a.iter().any(|x| x.as_i64() == Some(id)))
}

fn standin(id: i64) -> Option<i64> {
    data().raw["standin"][id.to_string()].as_i64()
}

/// A small stable hash, 0..1, of a string and a number (`draw`).
pub fn draw(text: &str, n: i32) -> f64 {
    let mut h = 0x811c_9dc5_u32 as i32 ^ n;
    for u in units(text) {
        h = (h ^ i32::from(u)).wrapping_mul(0x0100_0193);
    }
    h = (h ^ ((h as u32) >> 15) as i32).wrapping_mul(0x2c1b_3c6d);
    ((h ^ ((h as u32) >> 12) as i32) as u32) as f64 / 4_294_967_296.0
}

/// The roster as the game loaded it: DEX's creatures, or the classic one standing in for each; one entry a creature,
/// at the commonest rarity it is named with.
pub fn fauna_roster(entries: &[RosterEntry], dex: bool) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for e in entries {
        let as_id = if dex || !is_dex_id(e.id) {
            Some(e.id)
        } else {
            match e.own {
                Some(o) => o,
                None => standin(e.id),
            }
        };
        let Some(as_id) = as_id else { continue };
        match out.iter_mut().find(|x| x.0 == as_id) {
            Some(had) => {
                if rarity(e.rarity) > rarity(had.1) {
                    had.1 = e.rarity;
                }
            }
            None => out.push((as_id, e.rarity)),
        }
    }
    out
}

/// A roster's table: twenty mobile ids, slot i drawn by a hash of `salt` and i, then the cover seats each common and
/// uncommon monster the draw left out (`faunaTable`). `level_of` is a mobile's level (None: a person).
pub fn fauna_table(
    entries: &[Entry],
    salt: &str,
    level_of: &dyn Fn(i64) -> Option<f64>,
    window_slots: usize,
    window_max: usize,
) -> Vec<i64> {
    let mut used: Vec<(i64, i64)> = Vec::new();
    let get = |used: &Vec<(i64, i64)>, id: i64| used.iter().find(|x| x.0 == id).map_or(0, |x| x.1);
    let set = |used: &mut Vec<(i64, i64)>, id: i64, n: i64| match used.iter_mut().find(|x| x.0 == id) {
        Some(x) => x.1 = n,
        None => used.push((id, n)),
    };
    let mut out: Vec<i64> = Vec::new();
    let crowded = |out: &Vec<i64>, id: i64, i: usize| {
        let from = (i + 1).saturating_sub(window_slots);
        (from..i).filter(|&k| out.get(k) == Some(&id)).count() >= window_max
    };
    let nearest = |i: usize, ok: &dyn Fn(i64, char) -> bool| {
        let mut pick = None;
        let mut bd = f64::INFINITY;
        for &(id, r) in entries {
            let Some(lv) = level_of(id) else { continue };
            if !ok(id, r) {
                continue;
            }
            let d = (lv - (i as f64 + 1.0)).abs();
            if d < bd {
                bd = d;
                pick = Some(id);
            }
        }
        pick
    };
    for i in 0..SLOTS {
        let target = i as f64 + 1.0;
        let mut pool: Vec<(i64, f64)> = Vec::new();
        let mut total = 0.0;
        for &(id, r) in entries {
            let n = get(&used, id);
            if (r == 'V' && n != 0) || crowded(&out, id, i) {
                continue;
            }
            let mut w = rarity(r) / (1.0 + n as f64);
            match level_of(id) {
                None => {
                    if i < CLASS_FROM {
                        continue;
                    }
                }
                Some(lv) => {
                    let off = (lv - target).abs();
                    if off > SLOT_REACH {
                        continue;
                    }
                    w /= 1.0 + off / 2.0;
                }
            }
            pool.push((id, w));
            total += w;
        }
        let pick = if pool.is_empty() {
            let fresh = |id: i64, r: char| !(r == 'V' && get(&used, id) != 0);
            let near = |id: i64| (level_of(id).unwrap_or(0.0) - target).abs() <= 2.0 * SLOT_REACH;
            nearest(i, &|id, r| fresh(id, r) && !crowded(&out, id, i) && near(id))
                .or_else(|| nearest(i, &fresh))
                .or_else(|| nearest(i, &|_, _| true))
                .or_else(|| if i >= CLASS_FROM { entries.first().map(|e| e.0) } else { None })
                .unwrap_or(0)
        } else {
            let mut x = draw(salt, i as i32) * total;
            let mut pick = pool[pool.len() - 1].0;
            for &(id, w) in &pool {
                x -= w;
                if x < 0.0 {
                    pick = id;
                    break;
                }
            }
            pick
        };
        out.push(pick);
        let n = get(&used, pick);
        set(&mut used, pick, n + 1);
    }
    let mut cover: Vec<Entry> = entries
        .iter()
        .filter(|&&(id, r)| (r == 'C' || r == 'U') && level_of(id).is_some() && get(&used, id) == 0)
        .copied()
        .collect();
    dfo_js::sort_by(&mut cover, |a, b| {
        (rarity(b.1).partial_cmp(&rarity(a.1)).unwrap_or(std::cmp::Ordering::Equal)) as i8 as f64
    });
    for (id, _) in cover {
        let lv = level_of(id).unwrap_or(f64::NAN);
        let mut at = None;
        let mut ad = f64::INFINITY;
        for (i, &o) in out.iter().enumerate() {
            let d = (lv - (i as f64 + 1.0)).abs();
            if d > SLOT_REACH || get(&used, o) < 2 || d >= ad {
                continue;
            }
            at = Some(i);
            ad = d;
        }
        let Some(at) = at else { continue };
        let o = out[at];
        let n = get(&used, o);
        set(&mut used, o, n - 1);
        out[at] = id;
        set(&mut used, id, 1);
    }
    out
}

/// A biome's band of table indices: [the town at night, the wild by day, the wild by night]; None for no biome.
pub fn biome_band(key: &str) -> Option<[i64; 3]> {
    let i = biomes().iter().position(|b| b.0 == key)? as i64;
    let b = BIOME_TABLE_BASE + 3 * i;
    Some([b, b + 1, b + 2])
}

/// The table at a biome index, DEX's or the classic variant (and MUDEX's levels); None for no biome's index. The JS
/// keeps each table once made; the host may do the same.
pub fn biome_table(index: i64, dex: bool, mudex: bool) -> Option<Vec<i64>> {
    let off = index - BIOME_TABLE_BASE;
    if off < 0 {
        return None;
    }
    let (b, k) = biomes().get((off / 3) as usize).map(|b| (b, off % 3))?;
    let entries = match k {
        0 => town_roster(&b.1),
        1 => roster(&b.0, false),
        _ => roster(&b.0, true),
    };
    let salt = format!("{}/{k}", b.0);
    Some(fauna_table(
        &fauna_roster(&entries, dex),
        &salt,
        &|id| fauna_level_in(id, dex, mudex),
        WINDOW_SLOTS,
        WINDOW_MAX,
    ))
}

/// Whether a roaming band may stand on a map pixel past the Bay (`bandGroundPastBay`): the land is the player's own
/// trace, a biome answers there, and no place stands on it. The host hands in the land's answers.
pub fn band_ground_past_bay(
    traced: bool,
    biome_here: bool,
    arena_place: bool,
    capital: bool,
    place_name: &str,
) -> bool {
    traced && biome_here && !arena_place && !capital && place_name.is_empty()
}
