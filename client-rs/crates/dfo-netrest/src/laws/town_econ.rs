//! `src/net/townEconLaw.js`: a town's Prosperity, what it does to its counters' prices, the players' share, the registry
//! report and the card's own lines. The card's seat lines are the seats' (`seatTipOf`), so `townTipOf` and
//! `townPanelLinesOf` are left to the seat port; every line they add of their own is here.
//!
//! Full paths of the JS this module ports: `src/net/townEconLaw.js`.

use std::f64::consts::PI;

use serde_json::Value;

use super::region_clock::region_term_of;
use super::util::{kingdom_name, number, text_of, truthy};
use crate::js::{is_safe_integer, jsmath, num_str, round};

/// `src/net/townEconLaw.js` TOWN_ECON_TYPES: TownCity, TownHamlet, TownVillage.
pub const TOWN_ECON_TYPES: [f64; 3] = [0.0, 1.0, 2.0];
/// `src/net/townEconLaw.js` TOWN_BASE.
pub const TOWN_BASE: f64 = 50.0;
/// `src/net/townEconLaw.js` TOWN_PROSPERITY_MAX.
pub const TOWN_PROSPERITY_MAX: f64 = 100.0;
/// `src/net/townEconLaw.js` TOWN_CYCLE: each wave's amplitude and period in days.
pub const TOWN_CYCLE: [(f64, f64); 2] = [(12.0, 11.0), (6.0, 29.0)];
/// `src/net/townEconLaw.js` TOWN_STANDING_DIV.
pub const TOWN_STANDING_DIV: f64 = 5.0;
/// `src/net/townEconLaw.js` TOWN_EDICT_TERMS.
pub const TOWN_EDICT_TERMS: [(&str, f64); 5] =
    [("market-day", 6.0), ("festival", 8.0), ("open-gates", 3.0), ("levy", -6.0), ("curfew", -4.0)];
/// `src/net/townEconLaw.js` TOWN_RAID_TERM.
pub const TOWN_RAID_TERM: f64 = -15.0;
/// `src/net/townEconLaw.js` TOWN_PLAYERS_MAX.
pub const TOWN_PLAYERS_MAX: f64 = 30.0;
/// `src/net/townEconLaw.js` TOWN_SEA_LANE.
pub const TOWN_SEA_LANE: f64 = 2.0;
/// `src/net/townEconLaw.js` TOWN_SEA_LANES_MAX.
pub const TOWN_SEA_LANES_MAX: f64 = 3.0;
/// `src/net/townEconLaw.js` TOWN_BANDS: each band's name and least Prosperity, highest first.
pub const TOWN_BANDS: [(&str, f64); 5] =
    [("Booming", 85.0), ("Thriving", 65.0), ("Steady", 35.0), ("Struggling", 15.0), ("Destitute", 0.0)];
/// `src/net/townEconLaw.js` TOWN_PRICE_SWING.
pub const TOWN_PRICE_SWING: f64 = 0.25;
/// `src/net/townEconLaw.js` TOWN_FACTOR_FLOOR.
pub const TOWN_FACTOR_FLOOR: f64 = 0.7;
/// `src/net/townEconLaw.js` TOWN_DAY_MS.
pub const TOWN_DAY_MS: f64 = 86_400_000.0;
/// `src/net/townEconLaw.js` TOWN_SALE_MODES.
pub const TOWN_SALE_MODES: [&str; 2] = ["Sell", "SellMagic"];
/// `src/net/townEconLaw.js` TOWN_ECON_SOURCES and TOWN_ECON_WEIGHTS.
pub const TOWN_ECON_WEIGHTS: [(&str, f64); 4] = [("watch", 1.0), ("trade", 4.0), ("raid", 20.0), ("sea", 2.0)];
/// `src/net/townEconLaw.js` TOWN_ECON_CAPS.
pub const TOWN_ECON_CAPS: [(&str, f64); 4] = [("watch", 30.0), ("trade", 10.0), ("raid", 1.0), ("sea", 10.0)];
/// `src/net/townEconLaw.js` TOWN_SEA_REACH_PX.
pub const TOWN_SEA_REACH_PX: f64 = 1.0;
/// `src/net/townEconLaw.js` TOWN_SEA_TICK_S.
pub const TOWN_SEA_TICK_S: f64 = 600.0;
/// `src/net/townEconLaw.js` TOWN_ECON_DECAY.
pub const TOWN_ECON_DECAY: f64 = 0.8;
/// `src/net/townEconLaw.js` TOWN_ECON_DAYS.
pub const TOWN_ECON_DAYS: f64 = 14.0;
/// `src/net/townEconLaw.js` TOWN_ECON_HALF.
pub const TOWN_ECON_HALF: f64 = 150.0;
/// `src/net/townEconLaw.js` TOWN_ECON_KEPT_S.
pub const TOWN_ECON_KEPT_S: f64 = 300.0;
/// `src/net/townEconLaw.js` TOWN_ECON_SHARE_LEAST.
pub const TOWN_ECON_SHARE_LEAST: f64 = 1.0;
/// `src/net/townEconLaw.js` TOWN_WATCH_CLAIM_MAX.
pub const TOWN_WATCH_CLAIM_MAX: f64 = 12.0;
/// `src/net/townEconLaw.js` TOWN_WITNESS_KIND.
pub const TOWN_WITNESS_KIND: &str = "town";
/// `src/net/townEconLaw.js` TOWN_WITNESS_HOUR.
pub const TOWN_WITNESS_HOUR: f64 = 12.0;
/// `src/net/townEconLaw.js` TOWN_PLACE_ID_MIN.
pub const TOWN_PLACE_ID_MIN: f64 = 500_000.0;
/// `src/net/townEconLaw.js` TOWN_AUDIT_PAGE.
pub const TOWN_AUDIT_PAGE: f64 = 400.0;
/// `src/world/capitalLane.js` CAPITAL_LANE, the audit rank's one read.
pub const TOWN_AUDIT_CAPITAL_LANE: u32 = 0x341;
/// `src/net/townEconLaw.js` TOWN_TIP_PATRONS_MAX.
pub const TOWN_TIP_PATRONS_MAX: usize = 2;
/// `src/net/townEconLaw.js` TOWN_TIP_PATRONS_ROOM.
pub const TOWN_TIP_PATRONS_ROOM: usize = 5;
/// `src/net/townSeatLaw.js` SEAT_PIXEL_SPAN: the world's grid's half span.
pub const SEAT_PIXEL_SPAN: f64 = 8192.0;

/// `src/net/townEconLaw.js` `isEconTown(type)`.
pub fn is_econ_town(t: f64) -> bool {
    TOWN_ECON_TYPES.contains(&t)
}

/// `src/net/townEconLaw.js` `townKeyOf(px, py)`: a key that phases the market's waves alone (two towns may share one).
pub fn town_key_of(px: f64, py: f64) -> f64 {
    py * 1000.0 + px
}

/// `src/net/townEconLaw.js` `townSeaTerm(lanes)`.
pub fn town_sea_term(lanes: f64) -> f64 {
    if is_safe_integer(lanes) && lanes > 0.0 {
        jsmath::min(TOWN_SEA_LANES_MAX, lanes) * TOWN_SEA_LANE
    } else {
        0.0
    }
}

/// `src/net/townEconLaw.js` `townDayOf(ms)`.
pub fn town_day_of(ms: f64) -> f64 {
    jsmath::floor(ms / TOWN_DAY_MS)
}

/// FNV-1a over a short string, then a finaliser: `src/net/townEconLaw.js`'s `fnv`.
fn fnv(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for c in s.encode_utf16() {
        h ^= u32::from(c);
        h = h.wrapping_mul(0x0100_0193);
    }
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h
}

/// `src/net/townEconLaw.js` `townCycle(key, day)`: a town's own rise and fall on a real day.
pub fn town_cycle(key: f64, day: f64) -> f64 {
    let mut s = 0.0;
    for (i, (amp, days)) in TOWN_CYCLE.iter().enumerate() {
        let phase = f64::from(fnv(&format!("{}:{i}", num_str(key)))) / 4_294_967_296.0;
        s += amp * jsmath::sin(2.0 * PI * (day / days + phase));
    }
    s
}

/// `src/net/townEconLaw.js` `townSeatTerm(seat)`: a dressed seat's holder's Standing and Edict, 0 for none.
pub fn town_seat_term(seat: &Value) -> f64 {
    let h = &seat["holder"];
    if !truthy(Some(h)) {
        return 0.0;
    }
    let standing = h["standing"].as_f64().map_or(0.0, |s| (s - 50.0) / TOWN_STANDING_DIV);
    let edict = h["edict"].as_str().and_then(edict_term).unwrap_or(0.0);
    standing + edict
}

fn edict_term(e: &str) -> Option<f64> {
    TOWN_EDICT_TERMS.iter().find(|t| t.0 == e).map(|t| t.1)
}

/// A Prosperity held to the scale, a whole number: `src/net/townEconLaw.js`'s `held`.
pub fn held(p: f64) -> f64 {
    jsmath::max(0.0, jsmath::min(TOWN_PROSPERITY_MAX, round(if p.is_finite() { p } else { TOWN_BASE })))
}

/// `src/net/townEconLaw.js` `townProsperity`'s arguments.
#[derive(Clone, Debug)]
pub struct TownState<'a> {
    /// The town's key (townKeyOf).
    pub key: f64,
    /// Its location type.
    pub kind: f64,
    /// The real UTC day.
    pub day: f64,
    /// Its own seat, dressed (null for none).
    pub seat: &'a Value,
    /// A raid running at its gates.
    pub raided: bool,
    /// TE2's share, as `Number()` read it.
    pub players: f64,
    /// Its sea lanes.
    pub lanes: f64,
    /// Its region's prosperity, as `Number()` read it.
    pub regional: f64,
}

/// `src/net/townEconLaw.js` `townProsperity(t)`: a town's Prosperity on a real day, 0 to 100.
pub fn town_prosperity(t: &TownState) -> f64 {
    let share = if t.players.is_nan() { 0.0 } else { jsmath::max(0.0, jsmath::min(TOWN_PLAYERS_MAX, t.players)) };
    let size = [(0.0, 6.0), (1.0, 2.0), (2.0, -2.0)].iter().find(|(k, _)| *k == t.kind).map_or(0.0, |(_, s)| *s);
    held(
        TOWN_BASE
            + size
            + town_cycle(t.key, t.day)
            + town_seat_term(t.seat)
            + (if t.raided { TOWN_RAID_TERM } else { 0.0 })
            + share
            + town_sea_term(t.lanes)
            + region_term_of(t.regional),
    )
}

/// `src/net/townEconLaw.js` `townBandOf(p)`.
pub fn town_band_of(p: f64) -> &'static str {
    let h = held(p);
    TOWN_BANDS.iter().find(|(_, least)| h >= *least).map_or("Destitute", |b| b.0)
}

/// `src/net/townEconLaw.js` `townBuyFactor(p)`: what the town's counters ask.
pub fn town_buy_factor(p: f64) -> f64 {
    1.0 - (TOWN_PRICE_SWING * (held(p) - TOWN_BASE)) / TOWN_BASE
}

/// `src/net/townEconLaw.js` `townSaleFactor(p)`: what they pay, never more than 1.
pub fn town_sale_factor(p: f64) -> f64 {
    1.0 - (TOWN_PRICE_SWING * (held(p) - TOWN_BASE).abs()) / TOWN_BASE
}

/// `src/net/townEconLaw.js` `townExchangeFactors(p)`: a port's `(ask, pay)`.
pub fn town_exchange_factors(p: f64) -> (f64, f64) {
    (town_buy_factor(p), town_sale_factor(p))
}

/// `src/net/townEconLaw.js` `townShopFactor(p, mode, seatFactor)`: a counter's factor for a trade window's mode.
pub fn town_shop_factor(p: f64, mode: &str, seat_factor: f64) -> f64 {
    let ask = jsmath::max(TOWN_FACTOR_FLOOR, town_buy_factor(p) * seat_factor);
    if TOWN_SALE_MODES.contains(&mode) {
        return jsmath::min(town_sale_factor(p), ask);
    }
    if mode != "Buy" && mode != "Repair" {
        return 1.0;
    }
    ask
}

/// `src/net/townEconLaw.js` `townActivity(rows, today)`: the rows (`{ day, src, n }`) weighed by source and by age.
pub fn town_activity(rows: &Value, today: f64) -> f64 {
    let mut a = 0.0;
    for r in rows.as_array().into_iter().flatten() {
        let age = today - number(r.get("day"));
        let w = r["src"].as_str().and_then(|s| TOWN_ECON_WEIGHTS.iter().find(|t| t.0 == s)).map_or(0.0, |t| t.1);
        let n = number(r.get("n"));
        if (0.0..TOWN_ECON_DAYS).contains(&age) && w != 0.0 && n > 0.0 {
            a += w * n * decay(age);
        }
    }
    a
}

/// `TOWN_ECON_DECAY ** age` as V8 answers it for the whole ages a row can have (its pow and the platform's differ in the
/// last bit); any other age through `powf`.
fn decay(age: f64) -> f64 {
    const POW: [f64; 14] = [
        1.0,
        0.8,
        0.640_000_000_000_000_1,
        0.512_000_000_000_000_1,
        0.409_600_000_000_000_1,
        0.327_680_000_000_000_1,
        0.262_144_000_000_000_1,
        0.209_715_200_000_000_07,
        0.167_772_160_000_000_1,
        0.134_217_728_000_000_06,
        0.107_374_182_400_000_06,
        0.085_899_345_920_000_05,
        0.068_719_476_736_000_04,
        0.054_975_581_388_800_04,
    ];
    if age.trunc() == age && (0.0..14.0).contains(&age) {
        POW[age as usize]
    } else {
        TOWN_ECON_DECAY.powf(age)
    }
}

/// `src/net/townEconLaw.js` `townPlayersShare(a)`: half the most at TOWN_ECON_HALF, never the most.
pub fn town_players_share(a: f64) -> f64 {
    if a > 0.0 && a.is_finite() {
        (TOWN_PLAYERS_MAX * a) / (a + TOWN_ECON_HALF)
    } else if a == f64::INFINITY {
        TOWN_PLAYERS_MAX
    } else {
        0.0
    }
}

/// `src/net/townEconLaw.js` `townShareShown(share)`: one decimal.
pub fn town_share_shown(share: f64) -> f64 {
    round(share * 10.0) / 10.0
}

/// `src/net/townEconLaw.js` `townPixelIdOf(map)`: a map id's low 20 bits.
pub fn town_pixel_id_of(map: f64) -> f64 {
    f64::from(crate::js::to_uint32(map) & 0x000f_ffff)
}

/// A town's registry report: `src/net/townEconLaw.js` `townReportOf`'s answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TownReport {
    /// Its unsigned map id.
    pub map: f64,
    /// Its pixel.
    pub px: f64,
    /// Its pixel.
    pub py: f64,
    /// Its region, 0..70.
    pub region: f64,
    /// Its location's index (negative past the Bay).
    pub location: f64,
}

/// `src/net/townEconLaw.js` `townReportOf(raw)`: a canonical report, or None. Past the Bay a town is on the world's grid, its
/// map id a place of the port's own, its index negative.
pub fn town_report_of(raw: &Value) -> Option<TownReport> {
    let o = raw.as_object()?;
    let si = |k: &str| o.get(k).and_then(Value::as_f64).filter(|x| is_safe_integer(*x));
    let ok = |v: Option<f64>, max: f64| v.is_some_and(|x| (0.0..=max).contains(&x));
    let (map, px, py, region, location) = (si("map"), si("px"), si("py"), si("region"), si("location"));
    if !ok(map, 4_294_967_295.0) || map == Some(0.0) || !region.is_some_and(|r| (0.0..71.0).contains(&r)) {
        return None;
    }
    let m = map?;
    if ok(px, 999.0) && ok(py, 499.0) {
        if !ok(location, 9999.0) || town_pixel_id_of(m) != py? * 1000.0 + px? {
            return None;
        }
    } else {
        let grid = |v: Option<f64>| v.is_some_and(|x| x.abs() < SEAT_PIXEL_SPAN);
        let l = location?;
        if !grid(px) || !grid(py) || town_pixel_id_of(m) < TOWN_PLACE_ID_MIN || !(-2_147_483_647.0..0.0).contains(&l) {
            return None;
        }
    }
    Some(TownReport { map: m, px: px?, py: py?, region: region?, location: location? })
}

/// `src/net/townEconLaw.js` `townAuditRank(map, location)`: 0 the Bay's, 1 a capital's slice, 2 any other's past the Bay.
pub fn town_audit_rank(map: f64, location: f64) -> f64 {
    if location >= 0.0 {
        0.0
    } else if (crate::js::to_uint32(map) >> 20) & 0xfff == TOWN_AUDIT_CAPITAL_LANE {
        1.0
    } else {
        2.0
    }
}

/// `src/net/townEconLaw.js` `townReportText(t)`: a report as world_witness keeps it.
pub fn town_report_text(t: &TownReport) -> String {
    format!("[{},{},{},{},{}]", num_str(t.map), num_str(t.px), num_str(t.py), num_str(t.region), num_str(t.location))
}

/// `src/net/townEconLaw.js` `parseTownReport(s)`: a kept report read back, or None.
pub fn parse_town_report(s: &str) -> Option<TownReport> {
    let v: Value = serde_json::from_str(s).ok()?;
    let a = v.as_array().filter(|a| a.len() == 5)?;
    let raw = serde_json::json!({"map": a[0], "px": a[1], "py": a[2], "region": a[3], "location": a[4]});
    town_report_of(&raw).filter(|t| town_report_text(t) == s)
}

/// `src/net/townEconLaw.js` `townTrendWord(p, prev)`.
pub fn town_trend_word(p: f64, prev: f64) -> &'static str {
    if p > prev {
        "rising"
    } else if p < prev {
        "falling"
    } else {
        "flat"
    }
}

/// `src/net/townEconLaw.js` `townEconomyLine(p, prev)`: "Economy: Steady (50/100). Market flat." (the English).
pub fn town_economy_line(p: f64, prev: f64) -> String {
    let trend = match town_trend_word(held(p), held(prev)) {
        "rising" => "Market rising.",
        "falling" => "Market falling.",
        _ => "Market flat.",
    };
    format!("Economy: {} ({}/100). {trend}", town_band_of(p), num_str(held(p)))
}

fn pct_of(f: f64) -> f64 {
    round((1.0 - f).abs() * 100.0 + 1e-9)
}

/// `src/net/townEconLaw.js` `townPriceLine(p, seatFactor)`: what the town's counters ask everyone and pay.
pub fn town_price_line(p: f64, seat_factor: f64) -> String {
    let ask_f = town_shop_factor(p, "Buy", seat_factor);
    let (ask, pay) = (pct_of(ask_f), pct_of(town_shop_factor(p, "Sell", seat_factor)));
    let (a, y) = (num_str(ask), num_str(pay));
    if ask > 0.0 && ask_f > 1.0 {
        return format!("Shops here ask {a}% more and pay {y}% less than the region's usual prices.");
    }
    if ask > 0.0 {
        return if pay > 0.0 {
            format!("Shops here ask {a}% less and pay {y}% less than the region's usual prices.")
        } else {
            format!("Shops here ask {a}% less than the region's usual prices.")
        };
    }
    if pay > 0.0 {
        format!("Shops here ask the region's usual prices and pay {y}% less.")
    } else {
        "Shops here ask and pay the region's usual prices.".into()
    }
}

/// `src/net/townEconLaw.js` TOWN_REASONS: why a town stands where it does.
pub fn town_reason(id: &str) -> Option<&'static str> {
    Some(match id {
        "raid" => "A raid at its gates is hurting trade.",
        "market-day" => "Market Day draws trade.",
        "festival" => "The Festival draws visitors.",
        "open-gates" => "Open Gates draw trade.",
        "levy" => "The Levy weighs on trade.",
        "curfew" => "The Curfew keeps buyers home.",
        "players" => "Busy with travellers and traders.",
        "harbour" => "Its harbor brings trade.",
        _ => return None,
    })
}

/// `src/net/townEconLaw.js` `townReasonLine({ raided, edict, players, lanes })`: the strongest reason, or None.
pub fn town_reason_line(raided: bool, edict: Option<&str>, players: f64, lanes: f64) -> Option<&'static str> {
    if raided {
        return town_reason("raid");
    }
    if let Some(e) = edict.filter(|e| edict_term(e).is_some()) {
        return town_reason(e);
    }
    if players >= 1.0 {
        return town_reason("players");
    }
    if town_sea_term(lanes) > 0.0 {
        town_reason("harbour")
    } else {
        None
    }
}

/// `src/net/townEconLaw.js` `townAreaLine(area)`: the seat whose bailiwick a town is in and its holder (`area` a dressed seat or
/// null).
pub fn town_area_line(area: &Value) -> String {
    if !truthy(Some(area)) {
        return "No guild holds this area.".into();
    }
    let g = &area["holder"]["guild"];
    let guild = truthy(Some(g)).then(|| format!("{} <{}>", text_of(g.get("name")), text_of(g.get("tag"))));
    if area["tier"] == "crown" {
        let r = area["region"].as_f64();
        let crown = [(17.0, "daggerfall"), (23.0, "wayrest"), (20.0, "sentinel")]
            .iter()
            .find(|(k, _)| r == Some(*k))
            .map(|(_, c)| *c);
        let kingdom = crown.and_then(kingdom_name).map_or_else(|| arg_of(area.get("name"), "kingdom"), str::to_string);
        return match guild {
            Some(g) => format!("Under the Crown Charter of {kingdom}: held by {g}"),
            None => format!("Under the Crown Charter of {kingdom}: unheld"),
        };
    }
    let town = arg_of(area.get("name"), "town");
    match guild {
        Some(g) => format!("Under the Charter of {town}: held by {g}"),
        None => format!("Under the Charter of {town}: unheld"),
    }
}

/// A `t()` argument: `src/systems/textManager.js formatMessage` keeps the placeholder for an undefined one.
fn arg_of(v: Option<&Value>, name: &str) -> String {
    v.map_or_else(|| format!("{{{name}}}"), |v| text_of(Some(v)))
}

/// `src/net/townEconLaw.js` `townPatronsLine(patrons)`: the region's chapters' patrons, two by name and the rest a count.
pub fn town_patrons_line(patrons: &[Value]) -> Option<String> {
    let list = patrons
        .iter()
        .take(TOWN_TIP_PATRONS_MAX)
        .map(|g| {
            if truthy(g.get("tag")) {
                format!("{} <{}>", text_of(g.get("name")), text_of(g.get("tag")))
            } else {
                match g.get("name") {
                    None | Some(Value::Null) => String::new(),
                    v => text_of(v),
                }
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    if list.is_empty() {
        return None;
    }
    let more = patrons.len().saturating_sub(TOWN_TIP_PATRONS_MAX);
    Some(if more > 0 {
        format!("Chapter patrons in the region: {list} and {more} more")
    } else {
        format!("Chapter patrons in the region: {list}")
    })
}
