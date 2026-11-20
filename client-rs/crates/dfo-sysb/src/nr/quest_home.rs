//! The page's quests under its home (src/systems/questHome.js): the home's seed names the dice each quest item is
//! minted on, a quest taken is told with what the gold formula read, and the home's mint is laid over the page's.
//! The session's sends are the host's; this builds each frame and lays each answer.

use crate::js::{is_safe_integer, safe_int_v, to_number};
use dfo_items::inventory::is_gold_pieces;
use dfo_items::piece::print_of;
use dfo_items::Item;
use serde_json::{json, Map, Value};

/// src/net/realm/questBook.js's bounds.
pub const QUEST_RANK_MOST: f64 = 9.0;
pub const QUEST_POWER_MOST: f64 = 100.0;
pub const QUEST_PRICE_MOST: f64 = 4000.0;
/// The fields of a piece kept when the home's mint is laid over it.
pub const KEPT: [&str; 6] = ["uid", "equipSlot", "questItem", "questUID", "questSymbol", "questKey"];

fn word(s: &str, max: usize, extra: &[u8]) -> bool {
    (1..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || extra.contains(&b))
}

/// `QUEST_SEED_RE`: 16 lower hex digits.
pub fn quest_seed_ok(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
/// `QUEST_SYMBOL_RE`.
pub fn quest_symbol_ok(s: &str) -> bool {
    word(s, 48, b".-")
}
/// `QUEST_OUTCOME_RE`.
pub fn quest_outcome_ok(s: &str) -> bool {
    word(s, 48, b"-")
}

/// `questKeyOf(s, n, sym)`.
pub fn quest_key_of(s: &str, n: f64, sym: &str) -> String {
    format!("{s}|{}|{sym}", crate::js::number_to_string(n))
}
/// `questDiceName(sd, n, s, sym)`.
pub fn quest_dice_name(sd: &str, n: f64, s: &str, sym: &str) -> String {
    format!("quest|{sd}|{}|{s}|{sym}", crate::js::number_to_string(n))
}

/// `whole(v, most)`: a whole number from 0 to `most`, anything else 0.
pub fn whole(v: Option<&Value>, most: f64) -> f64 {
    let x = match v {
        None => f64::NAN,
        v => to_number(v),
    };
    let x = if x.is_nan() { 0.0 } else { x };
    crate::js::min(most, crate::js::max(0.0, x.trunc()))
}

/// The home's seed and the next roll's number.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestHome {
    pub sd: String,
    pub n: f64,
}

impl QuestHome {
    /// `setQuestHome(session, qs)`: a home with a quest door and a lawful seed, or None.
    pub fn new(has_quest_door: bool, qs: &Value) -> Option<Self> {
        let sd = qs.get("sd").and_then(Value::as_str).filter(|s| quest_seed_ok(s))?;
        has_quest_door.then(|| QuestHome { sd: sd.into(), n: whole(qs.get("n"), 1_000_000_000.0) })
    }
    /// `questDice(quest, symbol)`: the dice's name and the piece's key; the quest keeps the roll its first item took.
    pub fn quest_dice(&self, quest_name: &str, quest_roll: &mut Option<f64>, symbol: &str) -> Option<(String, String)> {
        if symbol.is_empty() {
            return None;
        }
        let r = *quest_roll.get_or_insert(self.n);
        Some((quest_dice_name(&self.sd, r, quest_name, symbol), quest_key_of(quest_name, r, symbol)))
    }
    /// `questTook(quest)`'s frame: the roll the next quest mints on moves past this one's. `guild` is the questor's
    /// guild (`guildGroup`, `rank`, `power`, `isNonMember`), `rp` the region's price adjustment.
    pub fn take_frame(
        &mut self,
        quest_name: &str,
        quest_roll: f64,
        faction_id: Option<&Value>,
        rp: Option<&Value>,
        guild: Option<&Value>,
    ) -> Value {
        self.n = crate::js::max(self.n, quest_roll + 1.0);
        let mut m = Map::new();
        m.insert("k".into(), "take".into());
        m.insert("s".into(), quest_name.into());
        m.insert("n".into(), crate::js::number(quest_roll));
        m.insert("f".into(), crate::js::number(whole(faction_id, 1_000_000.0)));
        m.insert("rp".into(), crate::js::number(whole(rp, QUEST_PRICE_MOST)));
        if let Some(g) = guild.filter(|g| g.is_object() && !crate::js::truthy(g.get("isNonMember"))) {
            m.insert(
                "g".into(),
                json!({
                    "gg": whole(g.get("guildGroup"), 1_000_000.0),
                    "rk": whole(g.get("rank"), QUEST_RANK_MOST),
                    "pw": whole(g.get("power"), QUEST_POWER_MOST),
                }),
            );
        }
        Value::Object(m)
    }
    /// The home's answer to a take: its `n` is the one the next quest mints on.
    pub fn took(&mut self, r: &Value) -> bool {
        if let Some(n) = safe_int_v(r.get("n")) {
            self.n = n;
        }
        r.get("ok") == Some(&Value::Bool(true))
    }
}

/// One item resource of a quest, as the mint reads it.
pub struct QuestPiece<'a> {
    /// `symbol.original`.
    pub symbol: String,
    pub gold_paid: bool,
    pub item: &'a mut Item,
}

/// `questAdopted(quest)`'s keys: a quest the home never took draws the home's next roll, and each piece that is not
/// gold takes its key. Answers the roll drawn, or None when nothing is asked (a roll already, or no piece).
pub fn quest_adopted(
    home: &QuestHome,
    quest_name: &str,
    quest_roll: Option<f64>,
    pieces: &mut [QuestPiece],
) -> Option<f64> {
    if quest_roll.is_some_and(is_safe_integer) || pieces.is_empty() {
        return None;
    }
    let roll = home.n;
    for p in pieces.iter_mut() {
        if !is_gold_pieces(p.item) {
            p.item.set("questKey", quest_key_of(quest_name, roll, &p.symbol).into());
        }
    }
    Some(roll)
}

/// `questMintLaid(quest, gold, items)`: the home's coin on a gold item not yet paid, its key and its piece over each
/// other; answers how many changed.
pub fn quest_mint_laid(
    quest_name: Option<&str>,
    quest_roll: Option<f64>,
    pieces: &mut [QuestPiece],
    gold: &Value,
    items: &Value,
) -> usize {
    let mut n = 0;
    for p in pieces.iter_mut() {
        let rec = &mut *p.item;
        if is_gold_pieces(rec) {
            let Some(coin) = safe_int_v(gold.get(&p.symbol)).filter(|&c| c > 0.0) else { continue };
            if p.gold_paid || rec.get("stackCount").and_then(Value::as_f64) == Some(coin) {
                continue;
            }
            rec.set_num("stackCount", coin);
            n += 1;
            continue;
        }
        let Some(made) = items.get(&p.symbol).filter(|m| m.is_object()) else { continue };
        let key = match (quest_name, quest_roll.filter(|r| is_safe_integer(*r))) {
            (Some(s), Some(r)) => Some(quest_key_of(s, r, &p.symbol)),
            _ => None,
        };
        if let Some(key) = key {
            if rec.str("questKey") != Some(key.as_str()) {
                rec.set("questKey", key.into());
                n += 1;
            }
        }
        let Some(made_item) = Item::from_value(made) else { continue };
        if print_of(rec) == print_of(&made_item) {
            continue;
        }
        let kept: Vec<(String, Value)> =
            KEPT.iter().filter_map(|k| rec.get(k).map(|v| ((*k).to_string(), v.clone()))).collect();
        rec.0.clear();
        for (k, v) in made_item.0 {
            rec.0.insert(k, v);
        }
        for (k, v) in kept {
            rec.0.insert(k, v);
        }
        n += 1;
    }
    n
}

/// `questOver(quest)`'s frame: the ending its questline's sheet settled on, when lawful.
pub fn over_frame(quest_name: &str, success: bool, outcome: Option<&str>) -> Value {
    let mut m = Map::new();
    m.insert("k".into(), "end".into());
    m.insert("s".into(), quest_name.into());
    m.insert("ok".into(), (if success { 1 } else { 0 }).into());
    if let Some(o) = outcome.filter(|o| quest_outcome_ok(o)) {
        m.insert("o".into(), o.into());
    }
    Value::Object(m)
}

/// `questRegardTold(quest, p, f, v)`'s frame, or None when a field is outside its law.
pub fn regard_frame(quest_name: &str, p: &Value, f: &Value, v: &Value) -> Option<Value> {
    let p = p.as_str().filter(|p| quest_symbol_ok(p))?;
    let f = safe_int_v(Some(f)).filter(|&f| f > 0.0)?;
    let v = safe_int_v(Some(v)).filter(|&v| v != 0.0)?;
    Some(json!({ "k": "rep", "s": quest_name, "p": p, "f": f, "v": v }))
}

/// `questLawTold(quest, v)`'s frame, or None.
pub fn law_frame(quest_name: &str, v: &Value) -> Option<Value> {
    let v = safe_int_v(Some(v)).filter(|&v| v != 0.0)?;
    Some(json!({ "k": "law", "s": quest_name, "v": v }))
}
