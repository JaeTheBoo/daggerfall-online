//! A strike's, a claim's and a find's silver as the pickup feed's haul cards (`src/ui/haulCards.js` silverHaul,
//! claimHauls, findHaul and haulWords' silver and note cards): `+N silver`, where it came from, the balance the
//! service answered, and the day's bar (combat silver, or a faucet's finds). The service struck the silver and said the
//! balance; these only word its answer.

use dfo_ui_social::pickup::{HaulTone, HaulWords, PickupEntry};
use serde_json::Value;

/// A haul card's hold, ms (`HAUL_HOLD_MS`).
pub const HAUL_HOLD_MS: f64 = 7200.0;
/// `haulCappedText`: a strike the day's combat cap refused.
pub const HAUL_CAPPED_TEXT: &str = "Daily silver cap reached";
/// `COMBAT_BAR_TEXT`.
pub const COMBAT_BAR_TEXT: &str = "Combat today";
/// `MARKS_COMBAT.perDay`, `MARKS_FAUCETS.find.perDay` and `.gather.perDay` (src/net/marksLaw.js).
pub const COMBAT_PER_DAY: f64 = 150.0;
pub const FIND_PER_DAY: f64 = 20.0;
pub const GATHER_PER_DAY: f64 = 30.0;

/// `CLAIM_SOURCE`: a combat claim's source, by its kind (`gate` for any other).
pub fn claim_source(kind: &str) -> &'static str {
    match kind {
        "raid" => "Town defended",
        "serpent" => "Serpent slain",
        "eg" => "Redoubt taken",
        "star" => "Star held",
        _ => "Breach closed",
    }
}

/// `FIND_SOURCE`: where a find's silver was found (`pile`'s for any other kind).
pub fn find_source(kind: &str) -> &'static str {
    match kind {
        "corpse" => "Found on the body",
        "search" => "Found in the search",
        "gather" => "Found while gathering",
        _ => "Found in the treasure",
    }
}

fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    v.get(k).filter(|x| !x.is_null())
}

/// `Number.isSafeInteger(v)`.
fn safe(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && n.abs() <= 9007199254740991.0)
}

/// `Number(n).toLocaleString('en-US')`: the cards' grouping.
fn num(n: f64) -> String {
    dfo_economy::js::locale_en(n)
}

/// `${v}` for a name or an id the answer carries.
fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => dfo_wire::relay::law::core::js_number_string(n.as_f64().unwrap_or(0.0)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        _ => "[object Object]".into(),
    }
}

/// A silver card: its key, count, source, balance and bar (`haulWords`' silver words).
fn silver_card(
    key: String,
    tone: HaulTone,
    count: f64,
    source: &str,
    balance: Option<f64>,
    bar: Option<(f64, f64, &str)>,
) -> PickupEntry {
    let row = bar.filter(|(_, max, _)| *max > 0.0).map(|(earned, max, words)| {
        (words.to_string(), (earned / max).clamp(0.0, 1.0), format!("{} / {}", num(earned), num(max)))
    });
    PickupEntry {
        key,
        name: "silver".into(),
        count: count.clamp(0.0, f64::from(u32::MAX)) as u32,
        hold: Some(HAUL_HOLD_MS),
        haul: Some(HaulWords {
            tone,
            plus: format!("+{}", num(count)),
            name: "silver".into(),
            sub: source.into(),
            end: balance.map(num).unwrap_or_default(),
            row,
            ..HaulWords::default()
        }),
        ..PickupEntry::default()
    }
}

/// `silverHaul(marks, { source, combat, cappedText, day })`: the silver a strike answered; a strike the cap refused
/// as a muted note (where `capped` words one); None for no silver.
pub fn silver_haul(
    marks: &Value,
    source: &str,
    combat: bool,
    capped: Option<&str>,
    day: Option<(f64, f64, &str)>,
) -> Option<PickupEntry> {
    if !marks.is_object() {
        return None;
    }
    let n = crate::js::number(marks.get("struck"));
    let n = if n.is_finite() { n.trunc() } else { 0.0 };
    if n <= 0.0 {
        let cap = marks.get("why").and_then(Value::as_str) == Some("cap");
        return capped.filter(|_| cap).map(|t| PickupEntry {
            key: "silver\u{2}capped".into(),
            count: 1,
            hold: Some(HAUL_HOLD_MS),
            haul: Some(HaulWords { tone: HaulTone::Note, note: t.into(), ..HaulWords::default() }),
            ..PickupEntry::default()
        });
    }
    let combat_day = get(marks, "combat").filter(|_| combat);
    let bar = match combat_day.and_then(|c| safe(c.get("earned"))) {
        Some(earned) => {
            let max =
                get(combat_day.unwrap_or(&Value::Null), "max").map_or(COMBAT_PER_DAY, |m| crate::js::number(Some(m)));
            Some((earned, max, COMBAT_BAR_TEXT))
        }
        None => day.filter(|(_, max, _)| *max > 0.0),
    };
    let balance = safe(marks.get("balance"));
    Some(silver_card(format!("silver\u{2}{source}"), HaulTone::Silver, n, source, balance, bar))
}

/// `findHaul(found, kind)`: a loot find's or a harvest's silver, its faucet's day its bar; None where none was struck.
pub fn find_haul(found: &Value, kind: &str) -> Option<PickupEntry> {
    if !found.is_object()
        || crate::js::number(found.get("struck")).partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
    {
        return None;
    }
    let (per_day, words) =
        if kind == "gather" { (GATHER_PER_DAY, "Gathering finds today") } else { (FIND_PER_DAY, "Finds today") };
    let today = found.get("today").unwrap_or(&Value::Null);
    let day = safe(today.get("found")).map(|f| (f, safe(today.get("max")).unwrap_or(per_day), words));
    silver_haul(found, find_source(kind), false, None, day)
}

/// `claimHauls(data, kind)`: a counted claim's strike (its day's combat bar, or the cap's muted card), the guild deed it
/// completed (the treasury's, brass) and each contract that paid it.
pub fn claim_hauls(data: &Value, kind: &str) -> Vec<PickupEntry> {
    if !data.is_object() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let marks = data.get("marks").unwrap_or(&Value::Null);
    out.extend(silver_haul(marks, claim_source(kind), true, Some(HAUL_CAPPED_TEXT), None));
    if let Some(deed) = get(data, "deed") {
        if let Some(n) = safe(deed.get("struck")).filter(|n| *n > 0.0) {
            let name = deed.get("guild").and_then(|g| get(g, "name"));
            let key = format!("deed\u{2}{}", name.map(text).unwrap_or_default());
            let source = format!("Guild deed: to {}", name.map_or("your guild".into(), text));
            out.push(silver_card(key, HaulTone::Treasury, n, &source, None, None));
        }
    }
    for c in data.get("contracts").and_then(Value::as_array).into_iter().flatten() {
        let Some(pay) = safe(c.get("pay")).filter(|n| *n > 0.0) else { continue };
        let guild = c.get("guild").unwrap_or(&Value::Null);
        let tag = match guild.get("tag").filter(|t| crate::js::truthy(t)) {
            Some(t) => format!("[{}]", text(t)),
            None => get(guild, "name").map_or("a guild".into(), text),
        };
        let key = format!("contract\u{2}{}", get(c, "contract").map_or(tag.clone(), text));
        let tax = crate::js::number(c.get("tax"));
        let taxed = if tax > 0.0 { format!(" ({} tax)", num(tax)) } else { String::new() };
        out.push(silver_card(key, HaulTone::Silver, pay, &format!("Contract{taxed} - {tag}"), None, None));
    }
    out
}
