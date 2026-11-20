//! The JS laws the sends need that dfo-wire keeps private or lacks, ported here (dfo-wire is final). Each cites its
//! JS home; each is a dfo-wire need.

use super::halo::is_coarse_node;
use crate::js::{is_finite, is_integer, number};
use crate::rooms;
use dfo_wire::relay::limits as L;
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;

fn re(s: &str) -> Regex {
    Regex::new(s).unwrap_or_else(|e| unreachable!("a fixed pattern: {e}"))
}

static ID: LazyLock<Regex> = LazyLock::new(|| re(r"^[A-Za-z0-9_-]{4,40}$"));
static WDUN_SEA: LazyLock<Regex> = LazyLock::new(|| re(r"^e(\d{1,3}),(\d{1,3})$"));
static RAID_KEY: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:(?:0|[1-5]?\d|6[01]):(?:0|[1-9]\d{0,3})|(?:6[2-9]|70):-[1-9]\d{0,7}):(?:0|[1-9]\d{0,6})$",
    )
});
static ROYAL: LazyLock<Regex> = LazyLock::new(|| re(r"^royal:(0|[1-9]\d{0,9}):(0|[1-9]\d{0,5})$"));
static SD_ROOM: LazyLock<Regex> =
    LazyLock::new(|| re(r"^sd:([1-9]\d{0,8})\.([0-9a-f]{16}|p(?:0|[1-9]\d?))$"));
static EG_ROOM: LazyLock<Regex> = LazyLock::new(|| re(r"^eg:[0-9a-f]{16}$"));
static KT_ROOM: LazyLock<Regex> = LazyLock::new(|| re(r"^kt:([0-9a-f]{8})\.([0-9a-f]{16})$"));
static ARENA: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^arena:(?:hall|b[0-9a-f]{16}|x(?:0|[1-9]\d{0,8})|p[ABCDEFGHJKMNPQRSTUVWXYZ2-9]{6})$")
});
static CARAVAN: LazyLock<Regex> = LazyLock::new(|| re(r"^caravan:([0-9a-f]{24})$"));
static OW_ID: LazyLock<Regex> = LazyLock::new(|| re(r"^([br])(-?\d{1,4})\.(-?\d{1,4})\.\d{1,9}$"));

/// wire.js ID_RE.
pub fn id_ok(s: &str) -> bool {
    ID.is_match(s)
}

/// wire.js `hitOwnerOf(data)`: a hit's foe's owner.
pub fn hit_owner_of(data: &Value) -> Option<String> {
    data.get("to")
        .and_then(Value::as_str)
        .filter(|t| id_ok(t))
        .map(str::to_string)
}

/// wire.js `seaVaultCell(h)`: a vault of the deep's cell, `"e<cx>,<cy>"`.
pub fn sea_vault_cell(h: Option<&Value>) -> bool {
    let Some(m) = h.and_then(Value::as_str).and_then(|s| WDUN_SEA.captures(s)) else {
        return false;
    };
    let n = |i: usize| m[i].parse::<i64>().unwrap_or(i64::MAX);
    n(1) < L::WDUN_SEA_CELLS_W && n(2) < L::WDUN_SEA_CELLS_H
}

/// wire.js `gatePlaceWire(s)`: a place's name as the wire carries it.
pub fn gate_place_wire(s: Option<&Value>) -> String {
    let raw = match s {
        None | Some(Value::Null) => String::new(),
        Some(v) => dfo_wire::relay::law::core::js_string(v),
    };
    let kept: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || " ',-".contains(*c))
        .collect();
    let one = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = one.chars().take(L::GATE_PLACE_MAX as usize).collect();
    cut.trim().to_string()
}

/// wire.js `gateLaneWire(d)`.
pub fn gate_lane_wire(d: f64) -> f64 {
    (d / L::GATE_LANE_SPAN_WIRE as f64).floor()
}

/// wire.js `sdLaneWire(s)`.
pub fn sd_lane_wire(s: f64) -> f64 {
    (s / L::SD_LANE_SPAN as f64).floor()
}

/// raid/raidLaw.js `raidLaneOfKey(key)`: 0 the Bay's, a province's above, -1 none.
pub fn raid_lane_of_key(key: Option<&Value>) -> i64 {
    let Some(k) = key.and_then(Value::as_str).filter(|k| RAID_KEY.is_match(k)) else {
        return -1;
    };
    let r: i64 = k
        .split(':')
        .next()
        .and_then(|r| r.parse().ok())
        .unwrap_or(-1);
    if !(0..71).contains(&r) {
        -1
    } else if r < 62 {
        0
    } else {
        r - 61
    }
}

/// siege/siegeRef.js `isRoyalRoom`.
pub fn is_royal_room(k: &str) -> bool {
    ROYAL.is_match(k)
}
/// superDungeon/sdLaw.js `isSdRoom`.
pub fn is_sd_room(k: &str) -> bool {
    SD_ROOM.captures(k).is_some_and(|m| {
        let o = &m[2];
        !o.starts_with('p') || o[1..].parse::<u32>().is_ok_and(|n| n < 64)
    })
}
/// eliteGates/egLaw.js `isEgRoom`.
pub fn is_eg_room(k: &str) -> bool {
    EG_ROOM.is_match(k)
}
/// ketch/ketchLaw.js `isKetchRoom`.
pub fn is_ketch_room(k: &str) -> bool {
    KT_ROOM.is_match(k)
}
/// arena/arenaLaw.js `isArenaRoom`.
pub fn is_arena_room(k: &str) -> bool {
    ARENA.is_match(k)
}
/// privateInterior.js `caravanKeyOf`.
pub fn is_caravan_room(k: &str) -> bool {
    CARAVAN.is_match(k)
}

/// online.js `bayMapPixel(x, y)`: a pixel of the Bay's own map.
pub fn bay_map_pixel(x: Option<&Value>, y: Option<&Value>) -> bool {
    is_integer(x)
        && is_integer(y)
        && (0.0..1000.0).contains(&number(x))
        && (0.0..500.0).contains(&number(y))
}

// ── grantLaw.js validGrantAsk ─────────────────────────────────

const GRANT_ASK_ID_MAX: f64 = 2_147_483_647.0;
const GRANT_RENEW_MAX: usize = 32;
const GRANT_TALLY_ROWS_MAX: usize = 32;
const GRANT_TALLY_COUNT_MAX: f64 = 10_000.0;
const GRANT_READER_REFUSALS: [&str; 10] = [
    "unsigned",
    "sender",
    "cell",
    "expired",
    "member",
    "marks",
    "dice",
    "twice",
    "ungranted",
    "stats",
];
/// grantLaw.js GRANT_RELAY_MIN.
pub const GRANT_RELAY_MIN: i64 = 218;

fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    is_integer(v) && (lo..=hi).contains(&number(v))
}

fn signed_grant(v: &Value) -> Option<Value> {
    (dfo_wire::gs::grant::valid_grant(v) && v.get("sg").is_some_and(Value::is_string))
        .then(|| v.clone())
}

/// grantLaw.js `grantModeOf(v)`.
pub fn grant_mode_of(v: &str) -> &'static str {
    match v {
        "off" => "off",
        "enforce" => "enforce",
        _ => "measure",
    }
}

/// grantLaw.js `validGrantAsk(m)`: an ask of the cell's grant authority, projected `k` first, or None.
pub fn valid_grant_ask(m: &Value) -> Option<Value> {
    let id = m.get("id");
    if !m.is_object() || !int_in(id, 0.0, GRANT_ASK_ID_MAX) {
        return None;
    }
    let id = id?.clone();
    match m.get("k").and_then(Value::as_str)? {
        "mint" => {
            let kind = m.get("kind").and_then(Value::as_str)?;
            let max = dfo_wire::gs::grant::GRANT_KINDS
                .iter()
                .find(|(k, _)| *k == kind && kind != "encr")?
                .1;
            int_in(m.get("n"), 1.0, max)
                .then(|| json!({"k": "mint", "id": id, "kind": kind, "n": m["n"]}))
        }
        "free" => {
            let gs = m.get("gs").and_then(Value::as_array)?;
            let ok = (1..=GRANT_RENEW_MAX).contains(&gs.len())
                && gs.iter().all(|g| int_in(Some(g), 0.0, GRANT_ASK_ID_MAX))
                && gs
                    .iter()
                    .enumerate()
                    .all(|(i, g)| !gs[..i].iter().any(|h| number(Some(h)) == number(Some(g))));
            ok.then(|| json!({"k": "free", "id": id, "gs": gs}))
        }
        k @ ("renew" | "carry") => {
            let grs = m.get("grs").and_then(Value::as_array)?;
            if grs.is_empty() || grs.len() > GRANT_RENEW_MAX {
                return None;
            }
            let grs: Option<Vec<Value>> = grs.iter().map(signed_grant).collect();
            Some(json!({"k": k, "id": id, "grs": grs?}))
        }
        "heir" => {
            let hs = m.get("hs").and_then(Value::as_array)?;
            if hs.is_empty() || hs.len() > GRANT_RENEW_MAX {
                return None;
            }
            let hs: Option<Vec<Value>> = hs
                .iter()
                .map(|x| {
                    let gr = signed_grant(x.get("gr")?)?;
                    let n = number(gr.get("n"));
                    let h = number(gr.get("h"));
                    let i = x.get("i");
                    let to = x.get("to").and_then(Value::as_str)?;
                    let ok = int_in(i, 0.0, n - 1.0) && !(h >= 0.0 && h != number(i)) && id_ok(to);
                    ok.then(|| json!({"gr": gr, "i": i, "to": to}))
                })
                .collect();
            Some(json!({"k": "heir", "id": id, "hs": hs?}))
        }
        "tally" => {
            let rows = m.get("rows").and_then(Value::as_array)?;
            if rows.is_empty() || rows.len() > GRANT_TALLY_ROWS_MAX {
                return None;
            }
            let rows: Option<Vec<Value>> = rows
                .iter()
                .map(|r| {
                    let o = r.get("o").and_then(Value::as_str).filter(|o| id_ok(o))?;
                    let why = r
                        .get("r")
                        .and_then(Value::as_str)
                        .filter(|w| GRANT_READER_REFUSALS.contains(w))?;
                    int_in(r.get("n"), 1.0, GRANT_TALLY_COUNT_MAX)
                        .then(|| json!({"o": o, "r": why, "n": r["n"]}))
                })
                .collect();
            Some(json!({"k": "tally", "id": id, "rows": rows?}))
        }
        _ => None,
    }
}

// ── overworldLaw.js ───────────────────────────────────────────

const OW_CELL_MARGIN_PX: f64 = 8.0;
const OW_WORLD_SALT: u32 = 1;
const OW_SPAWN_CHANCE: f64 = 0.3 + 0.1;
const OW_SPAWN_KEEP: f64 = 0.75;

/// gate/gateLaw.js `gateHash(...ns)`: FNV-1a with two mixes a number, as the JS's 32-bit arithmetic does it.
pub fn gate_hash(ns: &[f64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for n in ns {
        h ^= crate::js::int32(Some(&json!(n))) as u32;
        h = h.wrapping_mul(0x0100_0193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
    }
    h
}

/// overworldLaw.js `owCellSquare(roomKey)`: a cell's (or a node's) pixels, with the margin.
fn ow_cell_square(room: &str) -> Option<[f64; 4]> {
    let cell = L::WORLD_CELL as f64;
    let (x0, y0, x1, y1) = if rooms::is_cell_room(room) {
        let (x, y) = room.get(6..)?.split_once(',')?;
        let (x, y): (f64, f64) = (x.parse().ok()?, y.parse().ok()?);
        (x * cell, y * cell, (x + 1.0) * cell, (y + 1.0) * cell)
    } else if is_coarse_node(room) {
        let rest = room.strip_prefix("cell:")?;
        let (l, xy) = rest.split_once(':')?;
        let (x, y) = xy.split_once(',')?;
        let size = cell * 2f64.powi(l.parse().ok()?);
        let (x, y): (f64, f64) = (x.parse().ok()?, y.parse().ok()?);
        (x * size, y * size, (x + 1.0) * size, (y + 1.0) * size)
    } else {
        return None;
    };
    let m = OW_CELL_MARGIN_PX;
    Some([x0 - m, y0 - m, x1 + m, y1 + m])
}

fn in_square(s: Option<[f64; 4]>, x: Option<&Value>, y: Option<&Value>) -> bool {
    let Some([x0, y0, x1, y1]) = s else {
        return false;
    };
    let (x, y) = (number(x), number(y));
    is_finite(Some(&json!(x)))
        && is_finite(Some(&json!(y)))
        && x >= x0
        && x < x1
        && y >= y0
        && y < y1
}

/// overworldLaw.js `owIdInCell(id, roomKey)`.
pub fn ow_id_in_cell(id: &Value, room: &str) -> bool {
    let Some(m) = id.as_str().and_then(|s| OW_ID.captures(s)) else {
        return false;
    };
    let (cx, cy): (f64, f64) = (
        m[2].parse().unwrap_or(f64::NAN),
        m[3].parse().unwrap_or(f64::NAN),
    );
    let (x, y) = if &m[1] == "b" {
        (cx * 2.0, 499.0 - cy * 2.0)
    } else {
        (cx * 6.0, cy * 6.0)
    };
    in_square(ow_cell_square(room), Some(&json!(x)), Some(&json!(y)))
}

/// overworldLaw.js `owRowInCell(row, roomKey)`.
pub fn ow_row_in_cell(r: &Value, room: &str) -> bool {
    r.as_array()
        .is_some_and(|a| in_square(ow_cell_square(room), a.first(), a.get(1)))
}

/// wire.js `owWireRow` (a pixel pair, a seen time, a clear time or null) - kept or None.
fn ow_wire_row(r: &Value) -> Option<Vec<f64>> {
    let a = r.as_array().filter(|a| a.len() == 3 || a.len() == 4)?;
    let px = |v: &Value| is_integer(Some(v)) && number(Some(v)).abs() < L::WORLD_PIXEL_BOUND as f64;
    let pos = |v: &Value| is_finite(Some(v)) && number(Some(v)) >= 0.0;
    if !px(&a[0]) || !px(&a[1]) || !pos(&a[2]) {
        return None;
    }
    let mut w: Vec<f64> = a[..3].iter().map(|v| number(Some(v))).collect();
    if a.len() == 4 && !a[3].is_null() {
        if !pos(&a[3]) {
            return None;
        }
        w.push(number(Some(&a[3])));
    }
    Some(w)
}

/// overworldLaw.js `owRowSane(r)`: a row of a pixel the overworld spawns at, cleared no sooner than seen.
pub fn ow_row_sane(r: &Value) -> bool {
    let Some(w) = ow_wire_row(r) else {
        return false;
    };
    let unit =
        |k: f64| f64::from(gate_hash(&[f64::from(OW_WORLD_SALT), w[0], w[1], k])) / 4_294_967_296.0;
    unit(1.0) < OW_SPAWN_CHANCE && unit(3.0) < OW_SPAWN_KEEP && (w.len() < 4 || w[3] >= w[2])
}
