//! `src/net/aurumLaw.js`: the Aurum - its switch, the week's deeds, the packs' bonus, the daily deals' rotation (every
//! machine decides every day alike from the first) and the account card read on the way in.

use std::collections::HashMap;

use serde_json::{json, Map, Value};

use crate::js::{is_safe_integer, jsmath::max, jsmath::min, round};

const DAY_MS: f64 = 86_400_000.0;
/// src/net/aurumLaw.js `AURUM_MAX`: the most a balance may read.
pub const AURUM_MAX: f64 = 10_000_000.0;
/// src/net/aurumLaw.js `AURUM_DEEDS`: a witnessed deed's Aurum, the first of its kind in a UTC week.
pub const AURUM_DEEDS: [(&str, f64); 5] =
    [("gate", 30.0), ("eg", 30.0), ("serpent", 25.0), ("star", 20.0), ("raid", 15.0)];
/// src/net/aurumLaw.js `AURUM_PACKS` (src/net/shopLaw.js's `aurum` wares): id, Aurum, cents.
pub const AURUM_PACKS: [(&str, f64, f64); 4] = [
    ("aurum:500", 500.0, 499.0),
    ("aurum:1100", 1100.0, 999.0),
    ("aurum:2400", 2400.0, 1999.0),
    ("aurum:3900", 3900.0, 2999.0),
];
/// src/net/aurumLaw.js `AURUM_DEAL`: the share of its price a ware costs on its deal day.
pub const AURUM_DEAL: f64 = 0.75;
/// src/net/aurumLaw.js `AURUM_DAILY`: the daily deals' wares - id, deal price (src/net/shopLaw.js price x AURUM_DEAL), slot.
pub const AURUM_DAILY: [(&str, f64, &str); 20] = [
    ("kill:ashen", 375.0, "effect"),
    ("kill:voidrend", 750.0, "effect"),
    ("kill:pyre", 1125.0, "effect"),
    ("portal:runic", 600.0, "effect"),
    ("portal:daedric", 975.0, "effect"),
    ("portal:aetheric", 1500.0, "effect"),
    ("mount:spectral", 750.0, "effect"),
    ("mount:dawnfire", 1125.0, "effect"),
    ("mount:warhorse", 1875.0, "effect"),
    ("title:dawnbringer", 300.0, "name"),
    ("title:voidwalker", 525.0, "name"),
    ("title:eternalchampion", 750.0, "name"),
    ("icon:gatefire", 225.0, "icon"),
    ("icon:aurbis", 300.0, "icon"),
    ("icon:elderscroll", 225.0, "icon"),
    ("icon:azurastar", 225.0, "icon"),
    ("icon:redmountain", 300.0, "icon"),
    ("icon:hourglass", 225.0, "icon"),
    ("icon:sanguinerose", 150.0, "icon"),
    ("icon:whitegold", 150.0, "icon"),
];
/// src/net/aurumLaw.js `AURUM_DAILY_SLOTS`: how many of each slot a day shows, in the window's order.
pub const AURUM_DAILY_SLOTS: [(&str, usize); 3] = [("effect", 2), ("name", 1), ("icon", 2)];
/// src/net/aurumLaw.js `AURUM_DAILY_FROM`: the first day the rotation counts from (1 October 2026, UTC).
pub const AURUM_DAILY_FROM: f64 = 20727.0;

/// src/net/aurumLaw.js `aurumSwitchOf`: "on", "dev", else "off".
pub fn aurum_switch_of(v: Option<&Value>) -> &'static str {
    match v.and_then(Value::as_str) {
        Some("on") => "on",
        Some("dev") => "dev",
        _ => "off",
    }
}

/// src/net/aurumLaw.js `aurumWeekOf`: a UTC week's number, Monday its first day.
pub fn aurum_week_of(now_s: f64) -> f64 {
    (((now_s / 86_400.0).floor() + 3.0) / 7.0).floor()
}

/// src/net/aurumLaw.js `aurumWeekEndMs`: the next Monday at 00:00 UTC.
pub fn aurum_week_end_ms(week: f64) -> f64 {
    (week * 7.0 + 4.0) * DAY_MS
}

/// src/net/aurumLaw.js `aurumBonusOf`: a pack's share past the smallest pack's rate, a whole percent; 0 for anything else.
pub fn aurum_bonus_of(id: Option<&Value>) -> f64 {
    let Some((_, aurum, cents)) = id.and_then(Value::as_str).and_then(|i| AURUM_PACKS.iter().find(|p| p.0 == i)) else {
        return 0.0;
    };
    let (_, ba, bc) = AURUM_PACKS[0];
    max(0.0, round(((aurum / cents) / (ba / bc) - 1.0) * 100.0))
}

/// src/net/aurumLaw.js `aurumDealOf`: a price on its deal day, in whole Aurum.
pub fn aurum_deal_of(price: f64) -> f64 {
    round(price * AURUM_DEAL)
}

/// src/net/aurumLaw.js `aurumDailyById`: a daily ware by its id.
pub fn aurum_daily_by_id(id: Option<&Value>) -> Option<&'static (&'static str, f64, &'static str)> {
    let i = id?.as_str()?;
    AURUM_DAILY.iter().find(|d| d.0 == i)
}

/// src/net/aurumLaw.js `aurumPriceOf`: a ware's deal price, or 0.
pub fn aurum_price_of(id: Option<&Value>) -> f64 {
    aurum_daily_by_id(id).map_or(0.0, |d| d.1)
}

/// src/net/aurumLaw.js `aurumDayEndMs`: the next midnight, UTC.
pub fn aurum_day_end_ms(day: f64) -> f64 {
    (day + 1.0) * DAY_MS
}

/// src/net/aurumLaw.js `hashOf`: FNV-1a of `${day}:${id}`, in [0, 1).
fn hash_of(day: f64, id: &str) -> f64 {
    let mut h: u32 = 0x811c_9dc5;
    for c in format!("{}:{id}", crate::js::num_str(day)).encode_utf16() {
        h = (h ^ u32::from(c)).wrapping_mul(0x0100_0193);
    }
    f64::from(h) / 4_294_967_296.0
}

/// src/net/aurumLaw.js `aurumDailyOf`'s cache: the last day decided, and each ware's last day and run.
#[derive(Clone, Debug, Default)]
pub struct AurumDailyCache {
    at: Option<f64>,
    seen: HashMap<&'static str, f64>,
    run: HashMap<&'static str, f64>,
    days: HashMap<i64, Vec<&'static str>>,
}

impl AurumDailyCache {
    /// A cache that has decided nothing.
    pub fn new() -> Self {
        Self::default()
    }
}

/// src/net/aurumLaw.js `aurumDailyOf`: the day's wares, ids in slot order - in each slot the wares longest unseen, nudged by
/// the day's hash; a tie to the shorter run, then the hash, then the id; a slot short of wares hands its count on.
/// `eligible(id, day)` is the service's word.
pub fn aurum_daily_of(
    day: f64,
    eligible: &dyn Fn(&str, f64) -> bool,
    cache: &mut AurumDailyCache,
) -> Vec<&'static str> {
    if !is_safe_integer(day) {
        return vec![];
    }
    let want = max(day, AURUM_DAILY_FROM);
    if let Some(kept) = cache.days.get(&(want as i64)) {
        return kept.clone();
    }
    if cache.at.is_none_or(|at| want <= at) {
        cache.at = Some(AURUM_DAILY_FROM - 1.0);
        cache.seen.clear();
        cache.run.clear();
    }
    let mut picks: Vec<&'static str> = Vec::new();
    let mut d = cache.at.unwrap_or(AURUM_DAILY_FROM - 1.0) + 1.0;
    while d <= want {
        picks = Vec::new();
        let mut short = 0usize;
        for (slot, own) in AURUM_DAILY_SLOTS {
            let n = own + short;
            let mut pool: Vec<&'static str> =
                AURUM_DAILY.iter().filter(|x| x.2 == slot && eligible(x.0, d)).map(|x| x.0).collect();
            let nudge = min(2.5, max(0.0, pool.len() as f64 / n as f64 - 1.5));
            let seen = &cache.seen;
            let run = &cache.run;
            let key = |id: &str| seen.get(id).copied().unwrap_or(-1e9) + nudge * hash_of(d, id);
            dfo_js::sort_by(&mut pool, |a, b| {
                ({
                    let o = key(a) - key(b);
                    let r = run.get(b).copied().unwrap_or(0.0) - run.get(a).copied().unwrap_or(0.0);
                    let h = hash_of(d, a) - hash_of(d, b);
                    [o, r, h].into_iter().find(|x| *x != 0.0 && !x.is_nan()).map_or_else(
                        || a.cmp(b),
                        |x| if x < 0.0 { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater },
                    )
                }) as i8 as f64
            });
            let take: Vec<&'static str> = pool.into_iter().take(n).collect();
            short = n - take.len();
            picks.extend(take);
        }
        for id in &picks {
            if cache.seen.get(id) != Some(&(d - 1.0)) {
                cache.run.insert(id, d);
            }
            cache.seen.insert(id, d);
        }
        cache.days.insert(d as i64, picks.clone());
        d += 1.0;
    }
    cache.at = Some(want);
    picks
}

/// src/net/aurumLaw.js `aurumCardOf`: the Aurum's card as the account read carries it, checked on the way in, or None.
pub fn aurum_card_of(c: Option<&Value>) -> Option<Value> {
    let c = c?.as_object()?;
    let open = c.get("open")?.as_bool()?;
    let whole = |v: Option<&Value>, lo: f64, hi: f64| {
        v.and_then(Value::as_f64).filter(|x| is_safe_integer(*x) && *x >= lo && *x <= hi).map(Value::from)
    };
    let daily = c.get("daily");
    let week = c.get("week");
    let mut wares: Vec<Value> = Vec::new();
    for r in crate::peer::util::get(daily, "wares").and_then(Value::as_array).into_iter().flatten() {
        if let Some(d) = aurum_daily_by_id(crate::peer::util::get(Some(r), "id")) {
            if !wares.iter().any(|w| w["id"] == d.0) {
                let held = crate::peer::util::get(Some(r), "held") == Some(&Value::Bool(true));
                wares.push(json!({ "id": d.0, "aurum": d.1, "slot": d.2, "held": held }));
            }
        }
    }
    let mut deeds = Map::new();
    for (k, top) in AURUM_DEEDS {
        deeds.insert(
            k.into(),
            whole(crate::peer::util::get(crate::peer::util::get(week, "deeds"), k), 0.0, top).unwrap_or(json!(0)),
        );
    }
    const SAFE: f64 = 9_007_199_254_740_991.0;
    Some(json!({
        "open": open,
        "balance": whole(c.get("balance"), -AURUM_MAX, AURUM_MAX).unwrap_or(json!(0)),
        "daily": { "until": whole(crate::peer::util::get(daily, "until"), 1.0, SAFE), "wares": wares },
        "week": { "until": whole(crate::peer::util::get(week, "until"), 1.0, SAFE), "deeds": deeds },
    }))
}
