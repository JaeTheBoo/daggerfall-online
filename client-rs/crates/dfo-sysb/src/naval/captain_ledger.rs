//! The captain's ledger's rules (src/systems/naval/captainLedger.js): a crown's ranks and their perks, the standing a
//! deed is worth, the save's small doors, and the log in a captain's words. The ledger's own state machine
//! (`createCaptainLedger`) is not ported here.
//!
//! The client decides (src/systems/naval/captainLedger.js `standingFor`, the ledger's `deed`): the page moves a crown's regard off its own
//! fights. The server would need each ship's end (src/systems/naval/seaFight.js's record already holds them) to move it.

use dfo_sheet::js::intl_number;
use serde_json::{json, Value};

use super::ether_crossing::{in_ether_law, ETHER_WORD};
use crate::js::{number_to_string, round, to_fixed, to_int32};

pub const CAPTAIN_SAVE_VENDOR: &str = "Captain";
pub const CAPTAIN_SAVE_VERSION: f64 = 1.0;
pub const CROWN_STANDING_MAX: f64 = 999.0;
pub const CROWN_STANDING_MIN: f64 = -99.0;
pub const PERKS_REFUSED_AT: f64 = 25.0;
pub const LEGEND_STANDING: f64 = 10.0;
pub const LEAGUE_M: f64 = 4828.0;
pub const BOARD_TAKEN_MAX: usize = 64;
pub const CHARTS_MAX: usize = 8;
pub const CHARTS_RAISED_KEEP: usize = 64;
pub const DEALT_PORTS_MAX: usize = 64;
pub const SAILED_MAX_M: f64 = 1e10;
pub const MARQUE_UNTIL_MAX: f64 = 1e9;
pub const LOG_LIST_MAX: usize = 32;
pub const ETHER_CHARTED_MAX: usize = 4096;
pub const ETHER_HARVEST_KEEP: usize = 128;
pub const ETHER_FLEETS_KEEP: usize = 4;
pub const ETHER_WRACK_KEEP: usize = 16;
/// The sea's deepest league a season counts (src/net/sea/seaSeasonLaw.js `SEA_DEEPEST_MAX`).
pub const SEA_DEEPEST_MAX: f64 = 1365.0;
pub const LOG_TRADES: [&str; 5] = ["pirate", "merchant", "navy", "ether", "legend"];
pub const LOG_CONTRACTS: [&str; 5] = ["bounty", "hunt", "delivery", "salvage", "survey"];

/// A crown's rank (`CROWN_RANKS`' row).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrownRank {
    pub rank: usize,
    pub at: f64,
    pub key: &'static str,
    pub title: &'static str,
}
pub const CROWN_RANKS: [CrownRank; 5] = [
    CrownRank { rank: 0, at: f64::NEG_INFINITY, key: "unsworn", title: "Unsworn" },
    CrownRank { rank: 1, at: 15.0, key: "sworn", title: "Sworn Captain" },
    CrownRank { rank: 2, at: 50.0, key: "privateer", title: "Privateer" },
    CrownRank { rank: 3, at: 120.0, key: "commodore", title: "Commodore" },
    CrownRank { rank: 4, at: 250.0, key: "admiral", title: "Admiral" },
];

fn or0(v: f64) -> f64 {
    if v.is_nan() {
        0.0
    } else {
        v
    }
}

/// The rank a standing earns (`crownRankOf`); `standing` read as `Number(x) || 0`.
pub fn crown_rank_of(standing: f64) -> CrownRank {
    let s = or0(standing);
    CROWN_RANKS.iter().rev().find(|x| s >= x.at).copied().unwrap_or(CROWN_RANKS[0])
}

/// The next rank and the standing still wanting for it, or `None` at the top (`nextRankOf`).
pub fn next_rank_of(standing: f64) -> Option<(CrownRank, f64)> {
    let next = CROWN_RANKS.get(crown_rank_of(standing).rank + 1)?;
    Some((*next, (next.at - or0(standing)).max(0.0)))
}

/// What a rank brings in its crown's harbours (`RANK_PERKS`' row).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Perks {
    pub yard: f64,
    pub pay: f64,
    pub offers: f64,
    pub marque: bool,
    pub admiralty: bool,
    pub seasoned: bool,
    pub relief: bool,
}
const fn perks(yard: f64, pay: f64, offers: f64, b: [bool; 4]) -> Perks {
    Perks { yard, pay, offers, marque: b[0], admiralty: b[1], seasoned: b[2], relief: b[3] }
}
pub const RANK_PERKS: [Perks; 5] = [
    perks(0.0, 0.0, 0.0, [false, false, false, false]),
    perks(0.05, 0.1, 1.0, [false, false, false, false]),
    perks(0.1, 0.2, 1.0, [true, false, false, false]),
    perks(0.15, 0.3, 2.0, [true, true, true, false]),
    perks(0.2, 0.4, 2.0, [true, true, true, true]),
];

/// What a rank brings, or nothing while the crown hunts the captain (`perksOf`).
pub fn perks_of(rank: f64, notoriety: f64) -> Perks {
    if or0(notoriety) >= PERKS_REFUSED_AT {
        return RANK_PERKS[0];
    }
    RANK_PERKS[to_int32(rank).clamp(0, RANK_PERKS.len() as i32 - 1) as usize]
}

/// THE STANDING A DEED IS WORTH (`standingFor`): `act` 'sink' | 'board' | 'repel' | 'fire'; `faction` and `cargo` her
/// class's (`None` for no class).
pub fn standing_for(act: &str, faction: Option<&str>, cargo: Option<f64>, marque: bool) -> f64 {
    let Some(f) = faction else { return 0.0 };
    let size = f64::from(to_int32(cargo.unwrap_or(1.0)).clamp(1, 4));
    match f {
        "pirate" => {
            let k = match act {
                "sink" => 2.0,
                "board" => 3.0,
                "repel" => 2.0,
                _ => 0.0,
            };
            k * size
        }
        "merchant" | "navy" if marque => match act {
            "sink" => 2.0 * size,
            "board" => 3.0 * size,
            _ => 0.0,
        },
        "merchant" | "navy" => match act {
            "fire" => -5.0,
            "sink" => -8.0,
            "board" => -10.0,
            _ => 0.0,
        },
        _ => 0.0,
    }
}

fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite() && x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0)
}

/// A season's figures as a save may keep them, else `None` (`restoreSeason`).
pub fn restore_season(v: &Value) -> Option<Value> {
    let n = safe_int(v.get("n")).filter(|n| *n >= 1.0)?;
    let deepest = safe_int(v.get("deepest")).filter(|d| *d >= 0.0 && *d <= SEA_DEEPEST_MAX)?;
    let legends = safe_int(v.get("legends")).filter(|l| *l >= 0.0)?;
    Some(json!({ "n": n, "deepest": deepest, "legends": legends }))
}

/// A way out as the ledger keeps it: a whole pixel of the world's grid, never in the Eltheric Ocean's law (`wayOutOf`).
pub fn way_out_of(px: f64, py: f64) -> Option<(f64, f64)> {
    (px.is_finite() && py.is_finite() && px.abs() < 8192.0 && py.abs() < 8192.0 && !in_ether_law(px, py))
        .then(|| (px.floor(), py.floor()))
}

/// A saved departure as the log may keep it (`restoreDeparted`).
pub fn restore_departed(d: &Value, sailed: f64) -> Option<Value> {
    let port = d.get("port")?.as_str().filter(|p| (1..=64).contains(&crate::js::utf16_len(p)))?;
    let s = d.get("sailed")?.as_f64().filter(|s| s.is_finite() && *s >= 0.0 && *s <= sailed)?;
    Some(json!({ "port": port, "sailed": s }))
}

/// A new log, every count none (`newLog`).
pub fn new_log() -> Value {
    let zeros = |keys: &[&str]| Value::Object(keys.iter().map(|k| (k.to_string(), json!(0))).collect());
    json!({
        "sunk": zeros(&LOG_TRADES), "taken": zeros(&LOG_TRADES), "repelled": 0, "claimed": 0, "plunder": 0,
        "contracts": zeros(&LOG_CONTRACTS), "earned": 0, "traded": 0, "sailed": 0, "maps": 0, "islands": 0,
        "deepest": 0, "legends": [], "best": null, "departed": null,
    })
}

/// A new Eltheric record (`newEther`).
pub fn new_ether() -> Value {
    json!({ "charted": [], "legends": {}, "harvested": {}, "from": null, "crossings": 0, "heard": [], "season": null, "fleets": [], "wrack": [] })
}

/// Leagues, in words (`leagueWords`): "12.4 leagues".
pub fn league_words(m: f64) -> String {
    format!("{} leagues", to_fixed(or0(m).max(0.0) / LEAGUE_M, 1))
}

/// A trade's word in the log, one and many (`TRADE_WORD`, `TRADE_WORDS`).
pub fn trade_word(k: &str, one: bool) -> String {
    let (a, b) = match k {
        "pirate" => ("pirate", "pirates"),
        "merchant" => ("merchantman", "merchantmen"),
        "navy" => ("crown's ship", "crown's ships"),
        "ether" => return format!("{ETHER_WORD} {}", if one { "ship" } else { "ships" }),
        "legend" => ("legend", "legends"),
        _ => ("undefined", "undefined"),
    };
    (if one { a } else { b }).into()
}
/// A contract kind's word in the log (`CONTRACT_WORD`, `CONTRACT_WORDS`).
pub fn contract_word(k: &str, one: bool) -> String {
    let many = match k {
        "bounty" => "bounties",
        "hunt" => "hunts",
        "delivery" => "deliveries",
        "salvage" => "salvages",
        "survey" => "surveys",
        _ => "undefined",
    };
    if one && many != "undefined" {
        k.into()
    } else {
        many.into()
    }
}

/// A count as the log reads one: a number's own string, any other value as JS writes it.
fn shown(v: &Value) -> String {
    crate::js::value_to_string(v)
}
fn truthy(v: Option<&Value>) -> bool {
    crate::js::truthy(v)
}
fn num(v: Option<&Value>) -> f64 {
    crate::js::to_number(v)
}

/// THE LOG IN A CAPTAIN'S WORDS (`logLines`): `[label, value]` pairs.
pub fn log_lines(log: &Value) -> Vec<(String, String)> {
    let sum = |o: Option<&Value>| -> f64 {
        o.and_then(Value::as_object).map_or(0.0, |m| m.values().fold(0.0, |s, v| s + f64::from(to_int32(num(Some(v))))))
    };
    let gold = |n: f64| format!("{} gold", intl_number(round(n)));
    let by = |o: &Value, keys: &[&str], word: &dyn Fn(&str, bool) -> String| {
        keys.iter()
            .filter(|k| truthy(o.get(**k)))
            .map(|k| {
                let v = &o[*k];
                format!("{} {}", shown(v), word(k, v.as_f64() == Some(1.0)))
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let l = |a: &str, b: String| (a.to_string(), b);
    let ships = |k: &str| {
        let s = sum(log.get(k));
        if s != 0.0 {
            format!("{} - {}", number_to_string(s), by(&log[k], &LOG_TRADES, &trade_word))
        } else {
            "none".into()
        }
    };
    let mut lines = vec![
        l("Ships sunk", ships("sunk")),
        l("Ships taken", ships("taken")),
        l("Leagues sailed", league_words(num(log.get("sailed")))),
    ];
    if truthy(log.get("repelled")) {
        lines.push(l("Boarders thrown back", shown(&log["repelled"])));
    }
    if truthy(log.get("claimed")) {
        lines.push(l("Prizes claimed", shown(&log["claimed"])));
    }
    if truthy(log.get("plunder")) {
        lines.push(l("Plunder hauled", gold(num(log.get("plunder")))));
    }
    if truthy(log.get("best")) {
        let b = &log["best"];
        lines.push(l(
            "Richest prize",
            format!("{} ({})", crate::js::template_string(b.get("name")), gold(num(b.get("worth")))),
        ));
    }
    let done = sum(log.get("contracts"));
    if done != 0.0 {
        lines.push(l(
            "Contracts done",
            format!("{} - {}", number_to_string(done), by(&log["contracts"], &LOG_CONTRACTS, &contract_word)),
        ));
    }
    if truthy(log.get("earned")) {
        lines.push(l("Contract purses", gold(num(log.get("earned")))));
    }
    if truthy(log.get("traded")) {
        lines.push(l("Sold at the exchange", gold(num(log.get("traded")))));
    }
    if truthy(log.get("maps")) {
        let m = &log["maps"];
        lines.push(l(
            "Treasure found",
            format!("{} {}", shown(m), if m.as_f64() == Some(1.0) { "cache" } else { "caches" }),
        ));
    }
    if truthy(log.get("islands")) {
        lines.push((format!("{ETHER_WORD} isles charted"), shown(&log["islands"])));
    }
    if truthy(log.get("deepest")) {
        let d = &log["deepest"];
        lines.push((
            format!("Deepest {ETHER_WORD} waters"),
            format!("{} {} past the Veil", shown(d), if d.as_f64() == Some(1.0) { "league" } else { "leagues" }),
        ));
    }
    if let Some(ls) = log.get("legends").and_then(Value::as_array).filter(|a| !a.is_empty()) {
        lines.push(l("Legends ended", ls.iter().map(shown).collect::<Vec<_>>().join(", ")));
    }
    lines
}
