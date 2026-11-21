//! The delve host's rules (`src/scenes/delve/delveHost.js`): which dungeons stand no site, which kinds a dungeon can stand, a
//! press's site and weight off its key, the lines a site says, and the small geometry its foes are poured by. The
//! folds are dfo-loot `left::delve_fold`; the words are dfo-events `delve::words`.

use dfo_events::delve::law::{is_wave_kind, DELVE_KIND_NAMES};
use dfo_events::delve::words::{delve_line, delve_near};
use serde_json::Value;

use crate::js::{jsmath, truthy};

/// The row that stands no site when off.
pub const DELVE_PREF: &str = "dungeonEncounters";
/// A site's own key prefix on the ray.
pub const DELVE_KEY: &str = "delve:";
/// The near line is said this far past the ward (m).
pub const DELVE_NEAR_M: f64 = 6.0;
/// Out of a running Hold's ward this long, the player is told to go back (ms).
pub const DELVE_AWAY_SAY_MS: f64 = 2_000.0;
/// A carried flame or weight is held this far before its carrier and this high (m).
pub const DELVE_CARRY_AHEAD_M: f64 = 0.55;
pub const DELVE_CARRY_UP_M: f64 = 0.95;

/// `delveStandsNone(location)`: the row off (`pref_off`, getPref(DELVE_PREF) === false), no dungeon, a made level
/// (`made_level`, madeLevelOf != null), an arena's sand, an Abyss Hollow or Privateer's Hold.
pub fn delve_stands_none(location: Option<&Value>, pref_off: bool, made_level: bool) -> bool {
    if pref_off {
        return true;
    }
    let Some(l) = location else { return true };
    !truthy(l.get("hasDungeon"))
        || made_level
        || dfo_worldrules::arena::is_arena_floor(l)
        || l.get("superTier") == Some(&Value::Bool(true))
        || dfo_sysb::sw::start_dungeon::is_privateers_hold(l)
}

/// `delveKindsFor(location)`: every kind where the dungeon's encounter table has foes to stand (`table_has_foes`,
/// the host's read of encounterTableChoices), else the kinds not fought in waves.
pub fn delve_kinds_for(table_has_foes: bool) -> Vec<&'static str> {
    DELVE_KIND_NAMES.iter().copied().filter(|k| table_has_foes || !is_wave_kind(k)).collect()
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// `delveKeySite(key)`: a press's site off `delve:vault:<i>`, or -1.
pub fn delve_key_site(key: Option<&Value>) -> f64 {
    let s = key.filter(|k| !k.is_null()).map(crate::js::value_to_string).unwrap_or_default();
    match s.strip_prefix("delve:vault:") {
        Some(i) if digits(i) => crate::js::string_to_number(i),
        _ => -1.0,
    }
}

/// `delveKeyWeight(key)`: a press's weight off `delve:weight:<i>:<j>` (`j` one digit), as `(i, j)`, or None.
pub fn delve_key_weight(key: Option<&Value>) -> Option<(f64, f64)> {
    let s = key.filter(|k| !k.is_null()).map(crate::js::value_to_string).unwrap_or_default();
    let rest = s.strip_prefix("delve:weight:")?;
    let (i, j) = rest.rsplit_once(':')?;
    (digits(i) && j.len() == 1 && digits(j)).then(|| (crate::js::string_to_number(i), crate::js::string_to_number(j)))
}

/// `nearLine(site, k, look)`: the line a site says as the player first comes near it.
pub fn near_line(kind: &str, k: f64, look: &str) -> String {
    match kind {
        "hold" | "litany" | "vigil" | "brazier" | "weighing" => delve_near(kind, k, look),
        "wellsprings" => delve_near("springs", k, look),
        _ => delve_near("seals", k, look),
    }
}

/// `sealedLine(kind)`: what opens a sealed vault, said on its plaque.
pub fn sealed_line(kind: &str) -> String {
    let key = match kind {
        "hold" => "sealedHold",
        "litany" => "sealedLitany",
        "wellsprings" => "sealedSprings",
        "vigil" => "sealedVigil",
        "brazier" => "sealedBrazier",
        "weighing" => "sealedWeighing",
        _ => "sealedSeals",
    };
    delve_line("vault", key, 0.0, 0.0)
}

/// `wonLine(kind)`: the line a win says.
pub fn won_line(kind: &str) -> String {
    let table = match kind {
        "hold" | "litany" | "vigil" | "brazier" | "weighing" => kind,
        "wellsprings" => "springs",
        _ => "seals",
    };
    delve_line(table, "won", 0.0, 0.0)
}

/// `failedLine(kind, ev)`: the relic's light out, the sources' or the captain's time run, nobody left holding.
pub fn failed_line(kind: &str, ev: &Value) -> String {
    if truthy(ev.get("dark")) {
        return delve_line("vigil", "dark", 0.0, 0.0);
    }
    if truthy(ev.get("springs")) {
        return delve_line("springs", "outlasted", 0.0, 0.0);
    }
    if truthy(ev.get("outlasted")) {
        return delve_line("hold", "outlasted", 0.0, 0.0);
    }
    delve_line(if kind == "vigil" { "vigil" } else { "hold" }, "failed", 0.0, 0.0)
}

/// `bits(m)`: how many bits a mask holds (its 32-bit form, as the JS's `&=`).
pub fn bits(m: f64) -> u32 {
    crate::js::to_int32(m).count_ones()
}

/// `toward(site, p, m)`: a spot `m` from `p` toward the site's heart `(x, z)` (a poured foe stands clear of its source).
pub fn toward(heart: (f64, f64), p: [f64; 3], m: f64) -> [f64; 3] {
    let (dx, dz) = (heart.0 - p[0], heart.1 - p[2]);
    let h = jsmath::hypot2(dx, dz);
    // JS `Math.hypot(..) || 1`: 0 and NaN read as 1
    let d = if h == 0.0 || h.is_nan() { 1.0 } else { h };
    [p[0] + (dx / d) * m, p[1], p[2] + (dz / d) * m]
}
