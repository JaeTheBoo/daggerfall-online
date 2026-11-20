//! The HUD's one-off events off what the client heard: the speech bubbles (`ui/nameLayer.js`), the pickup feed's cards
//! (`ui/pickupFeed.js` showPickups, `ui/haulCards.js` claimHauls), the loot banners' arrivals (`systems/acquireWatch.js`
//! and `ui/lootBanner.js` bannerEntry) and the honour popups (`announceHonour`, from a claim's answer).
//!
//! Nothing here decides an outcome: a line, a take, a pack and a claim's answer are what the server and the take
//! already settled; these only word them for the window.

use dfo_intent::{Event, LootArrival, Pickup};
use dfo_items::naming::NameOpts;
use dfo_items::{Item, ItemRules};
use dfo_loot::rarity::Ladder;
use serde_json::Value;
use unicode_segmentation::UnicodeSegmentation;

/// `BUBBLE_CHARS`: the most UTF-16 units a bubble shows.
pub const BUBBLE_CHARS: usize = 100;
/// `BUBBLE_ELLIPSIS`.
pub const BUBBLE_ELLIPSIS: &str = "...";

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `graphemeCut(s, max)`: the longest run of whole graphemes within `max` UTF-16 units.
pub fn grapheme_cut(s: &str, max: usize) -> String {
    if utf16_len(s) <= max {
        return s.to_string();
    }
    let (mut out, mut n) = (String::new(), 0);
    for g in s.graphemes(true) {
        let l = utf16_len(g);
        if n + l > max {
            break;
        }
        out.push_str(g);
        n += l;
    }
    out
}

/// `bubbleText(text)`: cut at [`BUBBLE_CHARS`] with the mark that says it was cut.
pub fn bubble_text(text: &str) -> String {
    if utf16_len(text) <= BUBBLE_CHARS {
        return text.to_string();
    }
    grapheme_cut(text, BUBBLE_CHARS).trim_end_matches(js_space).to_string() + BUBBLE_ELLIPSIS
}

/// JS `trim`'s white space (`String.prototype.trim`): Unicode White_Space plus the BOM.
fn js_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

/// `bubbleLineOk(line)`: somebody else's line, in character, with something to say.
pub fn bubble_line_ok(line: &Value) -> bool {
    let Some(o) = line.as_object() else { return false };
    let truthy = |k: &str| dfo_items::js::truthy(o.get(k));
    let kind = o.get("kind").and_then(Value::as_str);
    if truthy("system") || truthy("mine") || matches!(kind, Some("ooc" | "roll" | "me")) {
        return false;
    }
    let nonempty = |k: &str| o.get(k).and_then(Value::as_str).is_some_and(|s| !s.is_empty());
    nonempty("id") && nonempty("text")
}

/// The bubble a chat line stands as over its speaker (`nameLayer.js` say: `bubbleLineOk`, then `bubbleSaid`), or None.
pub fn said_of(line: &Value) -> Option<Event> {
    if !bubble_line_ok(line) {
        return None;
    }
    let text = bubble_text(line["text"].as_str()?);
    if text.trim_matches(js_space).is_empty() {
        return None;
    }
    Some(Event::Said { id: line["id"].as_str()?.to_string(), text })
}

/// The honour popups a claim's answer earns (`sdClaims.js`, `serpentClaims.js`: `titleNew`, `auraNew`), a grant the
/// account did not hold before. `keys` is the claim's (title key, aura key).
pub fn claim_honours(data: &Value, keys: (&str, &str)) -> Vec<Event> {
    let mut out = Vec::new();
    if data.get("titleNew") == Some(&Value::Bool(true)) {
        out.push(Event::Honour { aura: false, key: keys.0.to_string() });
    }
    if data.get("auraNew") == Some(&Value::Bool(true)) {
        out.push(Event::Honour { aura: true, key: keys.1.to_string() });
    }
    out
}

/// `CLAIM_SOURCE`'s kinds a claim's silver comes from.
pub const CLAIM_KINDS: [&str; 5] = ["gate", "raid", "serpent", "eg", "star"];

/// `claimHauls(data, kind)` as the pickup band's cards: the strike's silver, the guild deed's and each contract's pay.
/// `Pickup` carries a name and a count only, so each silver card is `silver` and its count (the source, balance and
/// the day's bar are the haul card's own and stay with the JS's richer card); a strike the cap refused shows none.
pub fn claim_pickups(data: &Value) -> Vec<Pickup> {
    let silver = |n: i64| Pickup {
        name: "silver".into(),
        rarity: None,
        count: n.clamp(0, i64::from(u32::MAX)) as u32,
        gold: false,
    };
    let safe =
        |v: Option<&Value>| v.and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && n.abs() <= 9007199254740991.0);
    let mut out = Vec::new();
    // silverHaul: Math.trunc(Number(marks.struck) || 0)
    if let Some(n) = data.get("marks").filter(|m| m.is_object()).map(|m| js_trunc(m.get("struck"))) {
        if n > 0 {
            out.push(silver(n));
        }
    }
    if let Some(n) = safe(data.get("deed").and_then(|d| d.get("struck"))).filter(|n| *n > 0.0) {
        out.push(silver(n as i64));
    }
    for c in data.get("contracts").and_then(Value::as_array).into_iter().flatten() {
        if let Some(n) = safe(c.get("pay")).filter(|n| *n > 0.0) {
            out.push(silver(n as i64));
        }
    }
    out
}

/// `Math.trunc(Number(v) || 0)` for the counts a card reads, clamped to what a card can count.
fn js_trunc(v: Option<&Value>) -> i64 {
    let n = match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.trim().parse::<f64>().unwrap_or(0.0),
        Some(Value::Bool(true)) => 1.0,
        _ => 0.0,
    };
    if n.is_finite() {
        n.trunc().clamp(0.0, f64::from(u32::MAX)) as i64
    } else {
        0
    }
}

/// `pickupEntry(item, count)`: one card of the pickup feed, None for nothing or no count.
pub fn pickup_entry(ladder: &Ladder, item: &Item, count: f64) -> Option<Pickup> {
    let n = if count.is_finite() { count.trunc().clamp(0.0, f64::from(u32::MAX)) as u32 } else { 0 };
    if n == 0 {
        return None;
    }
    if dfo_items::inventory::is_gold_pieces(item) {
        return Some(Pickup { name: "Gold".into(), rarity: None, count: n, gold: true });
    }
    let mut name = ladder.rules.item_name_parts(item, NameOpts::default()).name;
    if name.is_empty() {
        name = item.str("name").filter(|s| !s.is_empty()).unwrap_or("Item").to_string();
    }
    Some(Pickup { name, rarity: ladder.rarity_attr(item), count: n, gold: false })
}

/// What one take moved, as the window shows it (`showPickups`): the cards for each piece, but a piece new to the player
/// in Rare or better takes no card (its banner says it, through [`AcquireWatch`]).
pub fn take_pickups(ladder: &Ladder, moved: &[(Item, f64)]) -> Vec<Pickup> {
    moved
        .iter()
        .filter(|(item, _)| !(announces(ladder, item) && !is_acquired(item)))
        .filter_map(|(item, n)| pickup_entry(ladder, item, *n))
        .collect()
}

/// `ACQUIRED_FIELD`.
pub const ACQUIRED_FIELD: &str = "acquired";
const TIERED_GROUPS: [&str; 5] = ["Weapons", "Armor", "Jewellery", "MensClothing", "WomensClothing"];
const BANNER_MIN_RANK: &str = "rare";

fn value_of(item: &Item) -> Value {
    Value::Object(item.0.clone())
}

fn is_card(item: &Item) -> bool {
    dfo_realm::iliac::items::is_iliac_card(&value_of(item))
}

fn card_of(item: &Item) -> Option<&'static dfo_realm::iliac::cards::Card> {
    item.str("card").and_then(dfo_realm::iliac::cards::card_by_id)
}

/// `isAcquired(item)`.
pub fn is_acquired(item: &Item) -> bool {
    item.get(ACQUIRED_FIELD) == Some(&Value::Bool(true))
}

/// `markable(item)`: a card, an artifact, a piece of a tiered group (not ammunition).
pub fn markable(rules: &ItemRules, item: &Item) -> bool {
    if is_card(item) || item.is_true("artifact") {
        return true;
    }
    item.str("group").is_some_and(|g| TIERED_GROUPS.contains(&g))
        && !(item.str("group") == Some("Weapons") && rules.is_ammunition(item))
}

/// `acquiredTier(item)`: a card's catalog tier, any other piece the pack's (`rarityAttr`).
pub fn acquired_tier(ladder: &Ladder, item: &Item) -> Option<String> {
    if is_card(item) {
        return card_of(item).map(|c| c.tier.clone()).filter(|t| dfo_loot::rarity::rarity(t).is_some());
    }
    ladder.rarity_attr(item)
}

fn tier_rank(tier: Option<&str>) -> i64 {
    tier.and_then(dfo_loot::rarity::rarity).map_or(-1, |r| r.rank as i64)
}

/// `tierAnnounces(tier)`: Rare and up.
pub fn tier_announces(tier: Option<&str>) -> bool {
    tier_rank(tier) >= tier_rank(Some(BANNER_MIN_RANK))
}

/// `announces(item)`.
pub fn announces(ladder: &Ladder, item: &Item) -> bool {
    tier_announces(acquired_tier(ladder, item).as_deref())
}

fn count_of(item: &Item) -> f64 {
    match item.get("stackCount").and_then(Value::as_f64) {
        Some(n) if n.fract() == 0.0 && n > 0.0 => n,
        _ => 1.0,
    }
}

/// `bannerEntry(arrival)`: one loot banner's data (the key is the card's for a card, else the arrival's own place).
pub fn banner_entry(ladder: &Ladder, item: &Item, count: f64, tier: &str, key: String) -> Option<LootArrival> {
    let rec = dfo_loot::rarity::rarity(tier)?;
    let count = if count.is_finite() { count.trunc().max(1.0).min(f64::from(u32::MAX)) as u32 } else { 1 };
    let card = if is_card(item) { card_of(item) } else { None };
    let mut name = match card {
        Some(c) => c.name.clone(),
        None => ladder.rules.item_long_name(item, NameOpts::default()),
    };
    if name.is_empty() {
        name = item.str("name").filter(|s| !s.is_empty()).unwrap_or("Item").to_string();
    }
    let cap = |s: &str| {
        s.chars().next().map(|c| c.to_uppercase().collect::<String>() + &s[c.len_utf8()..]).unwrap_or_default()
    };
    let kicker = if is_card(item) { format!("{} Card", rec.label) } else { ladder.tier_label(item) };
    let sub = if is_card(item) {
        card.map_or("Card".to_string(), |c| format!("{} card", cap(&c.kind)))
    } else {
        ladder.rules.book.of(item.template_index()).and_then(|t| t.name.clone()).unwrap_or_default()
    };
    let key = match card {
        Some(_) => format!("card\u{2}{}", item.str("card").unwrap_or("")),
        None => key,
    };
    Some(LootArrival { key, tier: tier.to_string(), name, kicker, sub, count })
}

/// `createAcquireWatch()`: each frame's new arrivals in the player's lists (pack, wagon, bag), marked as read.
#[derive(Debug, Default)]
pub struct AcquireWatch {
    primed: bool,
    totals: std::collections::HashMap<String, f64>,
    held: std::collections::HashSet<(usize, usize)>,
}

impl AcquireWatch {
    pub fn new() -> Self {
        Self::default()
    }

    /// Forget the baseline: the next frame is a new one.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// `observe(entity)`: the arrivals since the last call, each as its banner ([`Event::Loot`] when any), writing
    /// the `acquired` mark on every markable piece read. `new_pack` is the JS's new baseline (a new entity, a load, the
    /// creation and the frame it ends); `done` is the character's `chargenDone`.
    // shortcut: a card record is known by its (list, slot), not by the object as the JS's Set knows it; a pack
    // re-sorted in the same frame a stack comes back could miscount that card; keep records' ids when packs carry them.
    pub fn observe(
        &mut self,
        ladder: &Ladder,
        lists: &mut [&mut Vec<Item>],
        new_pack: bool,
        done: bool,
    ) -> Option<Event> {
        let prime = new_pack || !done || !self.primed;
        // the frame after a new baseline reads against it (the JS primes once per new pack)
        self.primed = done;
        let mut arrivals: Vec<LootArrival> = Vec::new();
        let mut now_totals: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
        let mut moved_in: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
        let mut face: Vec<(String, (usize, usize), bool)> = Vec::new();
        let mut now_held = std::collections::HashSet::new();
        for (li, list) in lists.iter_mut().enumerate() {
            for (si, item) in list.iter_mut().enumerate() {
                if !markable(ladder.rules, item) {
                    continue;
                }
                if is_card(item) {
                    let id = item.str("card").unwrap_or("").to_string();
                    let n = count_of(item);
                    *now_totals.entry(id.clone()).or_default() += n;
                    if !self.held.contains(&(li, si)) && is_acquired(item) {
                        *moved_in.entry(id.clone()).or_default() += n;
                    }
                    match face.iter_mut().find(|f| f.0 == id) {
                        None => face.push((id, (li, si), is_acquired(item))),
                        Some(f) if !is_acquired(item) => *f = (id, (li, si), false),
                        Some(_) => {}
                    }
                    now_held.insert((li, si));
                    item.0.insert(ACQUIRED_FIELD.into(), Value::Bool(true));
                    continue;
                }
                if is_acquired(item) {
                    continue;
                }
                item.0.insert(ACQUIRED_FIELD.into(), Value::Bool(true));
                if prime {
                    continue;
                }
                let tier = acquired_tier(ladder, item);
                if tier_announces(tier.as_deref()) {
                    let key = format!("item\u{2}{li}:{si}");
                    arrivals.extend(banner_entry(ladder, item, count_of(item), tier.as_deref().unwrap_or(""), key));
                }
            }
        }
        if !prime {
            for (id, (li, si), _) in &face {
                let total = now_totals.get(id).copied().unwrap_or(0.0);
                let rose =
                    total - self.totals.get(id).copied().unwrap_or(0.0) - moved_in.get(id).copied().unwrap_or(0.0);
                if rose <= 0.0 {
                    continue;
                }
                let item = &lists[*li][*si];
                let tier = acquired_tier(ladder, item);
                if tier_announces(tier.as_deref()) {
                    arrivals.extend(banner_entry(
                        ladder,
                        item,
                        rose,
                        tier.as_deref().unwrap_or(""),
                        format!("item\u{2}{li}:{si}"),
                    ));
                }
            }
        }
        self.totals = now_totals;
        self.held = now_held;
        (!arrivals.is_empty()).then_some(Event::Loot(arrivals))
    }
}

/// `isOocText(text)`: an aside out of character, `((` first.
pub fn is_ooc_text(text: &str) -> bool {
    text.trim_matches(js_space).starts_with("((")
}

/// A relay chat line as the chat log keeps it (`net/chat.js` `_line`): its `kind` read off the flag and the words
/// (`me` an action, `ooc` an aside), which is what the bubble's law reads.
pub fn chat_line(line: &Value) -> Value {
    let mut l = line.clone();
    let text = line.get("text").and_then(Value::as_str).unwrap_or("");
    let kind = if line.get("me") == Some(&Value::Bool(true)) {
        "me"
    } else if is_ooc_text(text) {
        "ooc"
    } else {
        ""
    };
    if let Some(o) = l.as_object_mut() {
        o.insert("kind".into(), Value::from(kind));
    }
    l
}
