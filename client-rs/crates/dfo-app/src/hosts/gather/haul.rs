//! A harvest's answer as the pickup feed's haul cards (src/ui/haulCards.js `storesHaul`, `harvestHauls` and
//! `haulWords`' goods words): the goods' card with its XP and rank bar, a Motherlode's one card, then a find's, a
//! gem's and a second find's. Where the goods went (src/net/bagLaw.js `goodsWhere`) is said here too. The service
//! counted every unit; these only word its answer.

use std::sync::OnceLock;

use dfo_items::{ItemRules, Rri};
use dfo_trades::professions::items::material_count_label;
use dfo_trades::professions::law::{profession_name, rank_of_xp, xp_for_rank, PROF_RANK_MAX};
use dfo_trades::professions::materials::material;
use dfo_ui_social::pickup::{HaulTone, HaulWords, PickupEntry, Rarity};
use serde_json::Value;

/// `HAUL_HOLD_MS`: a gather card holds 7.2 s.
pub const HAUL_HOLD_MS: f64 = 7200.0;
/// `LODE_HOLD_MS`: a Motherlode's card holds 9 s.
pub const LODE_HOLD_MS: f64 = 9000.0;

/// The item rules the material names are read from.
pub fn rules() -> &'static ItemRules {
    static RULES: OnceLock<ItemRules> = OnceLock::new();
    RULES.get_or_init(|| ItemRules::new(Rri::default()))
}

/// `materialCountLabel(key, n)`.
pub fn label(key: &str, n: f64, cc_on: bool) -> String {
    material_count_label(rules(), key, n, cc_on)
}

/// `Number(v) || 0`.
pub fn num(v: Option<&Value>) -> f64 {
    let n = match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.trim().parse().unwrap_or(0.0),
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        _ => 0.0,
    };
    if n.is_finite() {
        n
    } else {
        0.0
    }
}

/// `Number.isSafeInteger(v)`.
fn safe(v: Option<&Value>) -> Option<i64> {
    v.and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && n.abs() <= 9007199254740991.0).map(|n| n as i64)
}

fn group(n: f64) -> String {
    dfo_economy::js::locale_en(n)
}

/// `TIER_RARITY`: a material's tier as the cards colour it.
// shortcut: the loot's tiers are taken as on (lootRarity.js lootRarityOn); read the player's setting once a row carries it.
fn tier_rarity(tier: Option<f64>) -> Option<Rarity> {
    match tier? as i64 {
        3 => Some(Rarity::Magic),
        4 => Some(Rarity::Rare),
        5 => Some(Rarity::Legendary),
        6 => Some(Rarity::Artifact),
        _ => None,
    }
}

/// `rankProgress(xp)`: a rank's progress to the next, 0-1.
pub fn rank_progress(xp: f64) -> f64 {
    let x = xp.max(0.0);
    let r = rank_of_xp(x);
    if r >= PROF_RANK_MAX {
        return 1.0;
    }
    let (lo, hi) = (xp_for_rank(r), xp_for_rank(r + 1.0));
    if hi > lo {
        ((x - lo) / (hi - lo)).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// The Stores' whole count of a material after a harvest (own, bought and gold's).
fn held_of(store: Option<&Value>) -> Option<i64> {
    let s = store.filter(|s| s.is_object())?;
    let n = num(s.get("own")) + num(s.get("bought")) + num(s.get("gold"));
    (n.fract() == 0.0).then_some(n as i64)
}

/// A Motherlode's own words on its card (`haulWords`' `lode`): its silver, the purse, its twenty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LodeWords {
    pub silver: String,
    pub held: String,
    pub miners: String,
}

/// One haul card: the feed's entry, and a Motherlode's own words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub entry: PickupEntry,
    pub lode: Option<LodeWords>,
}

/// `storesHaul(key, qty, { held, name, sub, where })` as its card's words.
fn stores_card(
    key: &str,
    qty: f64,
    held: Option<i64>,
    name: Option<&str>,
    sub: &str,
    carried: bool,
    cc: bool,
) -> Option<Card> {
    let n = qty.trunc();
    if n <= 0.0 {
        return None;
    }
    let place = if carried { "Carried" } else { "Stores" };
    let tag = held.map_or_else(|| place.to_string(), |h| format!("{place} {}", group(h as f64)));
    let shown = name.map_or_else(|| label(key, n, cc), str::to_string);
    let entry = PickupEntry {
        key: format!("stores\u{2}{key}{}", name.map(|x| format!("\u{2}{x}")).unwrap_or_default()),
        name: shown.clone(),
        rarity: tier_rarity(material(key).map(|m| m.tier)),
        count: n.min(f64::from(u32::MAX)) as u32,
        hold: Some(HAUL_HOLD_MS),
        haul: Some(HaulWords {
            tone: HaulTone::Stores,
            plus: format!("+{}", group(n)),
            name: shown,
            sub: sub.into(),
            tag,
            ..HaulWords::default()
        }),
        ..PickupEntry::default()
    };
    Some(Card { entry, lode: None })
}

/// `harvestHauls(d, { name, note })`: the answer's `data` as its cards. `name` a kind's own name for the goods (a
/// catch's species), `note` the act's words.
pub fn harvest_hauls(d: &Value, name: Option<&str>, note: &str, cc: bool) -> Vec<Card> {
    let Some(mat) = d.get("material").and_then(Value::as_str) else { return Vec::new() };
    let carried = d.get("carry") == Some(&Value::Bool(true));
    let lost_list = d.pointer("/put/lost").and_then(Value::as_array).filter(|_| carried);
    let lost = |k: &str| {
        lost_list.map_or(0.0, |l| {
            l.iter().filter(|x| x.get("key").and_then(Value::as_str) == Some(k)).map(|x| num(x.get("n"))).sum()
        })
    };
    let came = |k: &str, n: f64| (n - lost(k)).max(0.0);
    let qty = num(d.get("qty"));
    let main_came = came(mat, qty);
    let store = |c: &str, s: &str| d.get(if carried { c } else { s });
    let sub = name.map(|_| format!("as {}", label(mat, if qty != 0.0 { qty } else { 1.0 }, cc))).unwrap_or_default();
    let Some(mut main) = stores_card(
        mat,
        if main_came > 0.0 { main_came } else { qty },
        held_of(store("carried", "store")),
        name,
        &sub,
        carried,
        cc,
    ) else {
        return Vec::new();
    };
    let words = main.entry.haul.as_mut().expect("a stores card has words");
    if main_came < 1.0 {
        main.entry.count = 0;
        words.plus = "+0".into();
        words.sub = "left where gathered - no room".into();
    }
    let profession = d.pointer("/track/profession").and_then(Value::as_str);
    let xp = num(d.get("xp")).trunc();
    if let (Some(p), true) = (profession, xp > 0.0) {
        let rank = num(d.pointer("/track/rank"));
        let progress = rank_progress(num(d.pointer("/track/xp")));
        let end = if rank != 0.0 { group(rank) } else { String::new() };
        words.row = Some((format!("+{} {} XP", group(xp), profession_name(p)), progress, end));
    }
    let head = note.trim().trim_start_matches('(').trim_end_matches(')').trim().to_string();
    words.head.clone_from(&head);
    let lode = d.get("motherlode").is_some_and(|v| v.as_bool() != Some(false) && !v.is_null());
    if lode {
        let node = d.get("node").and_then(Value::as_str).unwrap_or(mat);
        main.entry.key = format!("lode\u{2}{node}");
        main.entry.hold = Some(LODE_HOLD_MS);
        words.tone = HaulTone::Lode;
        words.head = if head.is_empty() { "Motherlode".into() } else { format!("Motherlode - {head}") };
        let silver = safe(d.pointer("/marks/struck")).filter(|s| *s > 0).unwrap_or(0);
        let balance = safe(d.pointer("/marks/balance"));
        let miners = safe(d.pointer("/lode/struck")).map(|s| {
            format!("{s} / {} miners", d.pointer("/lode/strikers").map_or("20".into(), |v| num(Some(v)).to_string()))
        });
        main.lode = Some(LodeWords {
            silver: if silver > 0 { format!("+{} silver", group(silver as f64)) } else { String::new() },
            held: match balance {
                Some(b) if silver > 0 => format!("you hold {}", group(b as f64)),
                _ => String::new(),
            },
            miners: miners.unwrap_or_default(),
        });
        // the card draws its own row from the same words
        if let (Some(h), Some(l)) = (main.entry.haul.as_mut(), main.lode.as_ref()) {
            h.lode = Some((l.silver.clone(), l.held.clone(), l.miners.clone()));
        }
    }
    let mut out = vec![main];
    if !lode {
        if let Some(f) = d.get("marks").and_then(|m| dfo_net::haul_cards::find_haul(m, "gather")) {
            out.push(Card { entry: f, lode: None });
        }
    }
    if let Some(gem) = d.get("gem").and_then(Value::as_str).filter(|g| !g.is_empty()) {
        let sub = if material(gem).is_some_and(|m| m.family == "gems") { "a gem" } else { "" };
        out.extend(stores_card(gem, came(gem, 1.0), held_of(store("gemCarried", "gemStore")), None, sub, carried, cc));
    }
    let x_carried = carried && !dfo_trades::professions::ground::extra_stored(d);
    if let Some(extra) = d.get("extra").and_then(Value::as_str).filter(|e| !e.is_empty()) {
        let xq = match num(d.get("extraQty")) {
            0.0 => 1.0,
            n => n,
        };
        let held = held_of(d.get(if x_carried { "extraCarried" } else { "extraStore" }));
        out.extend(stores_card(extra, came(extra, xq), held, None, "", x_carried, cc));
    }
    out
}

/// `goodsWhere(d)`: where a harvest's goods went, as its line says it.
pub fn goods_where(d: &Value) -> String {
    if d.get("carry") != Some(&Value::Bool(true)) {
        return "to your Stores".into();
    }
    let put = |k: &str| num(d.pointer(&format!("/put/{k}"))).trunc();
    let (bag, pack, left) = (put("bag"), put("pack") + put("over"), put("left"));
    let left_words = format!("left where {} gathered", if left == 1.0 { "it was" } else { "they were" });
    if bag <= 0.0 && pack <= 0.0 && left > 0.0 {
        return format!("- all {left_words}: no room in your bag or pack");
    }
    let to = match (bag > 0.0, pack > 0.0) {
        (true, true) => "to your bag and pack",
        (false, true) => "to your pack",
        _ => "to your bag",
    };
    let said = if put("over") > 0.0 { format!("{to} - your pack is over its weight") } else { to.into() };
    if left > 0.0 {
        format!("{said} - {left} {left_words}: no room")
    } else {
        said
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_harvest_holds_7_2_s_and_a_motherlode_9_s() {
        let d = json!({ "material": "metal:silver", "qty": 3, "xp": 30, "track": { "profession": "mining", "rank": 12, "xp": 1500 } });
        let cards = harvest_hauls(&d, None, " (every strike on the glint)", false);
        assert_eq!(cards.len(), 1);
        let c = &cards[0].entry;
        assert_eq!(c.hold, Some(7200.0));
        assert_eq!(c.count, 3);
        let w = c.haul.as_ref().unwrap();
        assert_eq!(w.head, "every strike on the glint");
        assert_eq!(w.row.as_ref().unwrap().0, "+30 Mining XP");
        let lode = json!({ "material": "metal:silver", "qty": 5, "motherlode": true, "node": "mlode:1",
            "marks": { "struck": 10, "balance": 1380 }, "lode": { "struck": 4, "strikers": 20 } });
        let cards = harvest_hauls(&lode, None, "", false);
        assert_eq!(cards.len(), 1, "a Motherlode is one card");
        assert_eq!(cards[0].entry.hold, Some(9000.0));
        assert_eq!(cards[0].entry.key, "lode\u{2}mlode:1");
        let l = cards[0].lode.as_ref().unwrap();
        assert_eq!(
            (l.silver.as_str(), l.held.as_str(), l.miners.as_str()),
            ("+10 silver", "you hold 1,380", "4 / 20 miners")
        );
        let row = cards[0].entry.haul.as_ref().and_then(|h| h.lode.clone());
        assert_eq!(row, Some(("+10 silver".into(), "you hold 1,380".into(), "4 / 20 miners".into())));
    }

    #[test]
    fn a_carried_harvest_counts_what_came() {
        let d = json!({ "material": "metal:silver", "qty": 2, "carry": true, "put": { "bag": 0, "pack": 0, "left": 2,
            "lost": [{ "key": "metal:silver", "n": 2 }] } });
        let c = &harvest_hauls(&d, None, "", false)[0].entry;
        assert_eq!((c.count, c.haul.as_ref().unwrap().sub.as_str()), (0, "left where gathered - no room"));
        assert_eq!(goods_where(&d), "- all left where they were gathered: no room in your bag or pack");
        assert_eq!(goods_where(&json!({})), "to your Stores");
    }
}
