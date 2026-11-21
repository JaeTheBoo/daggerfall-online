//! The pack watch online (src/systems/packWatch.js packRead): each second the character's lists are read, and a piece
//! the home does not hold yet, or more of a stacking kind than it counted, is told to it as an arrival (`as`). The
//! answer (`rs`) names the piece's new uid, says the home has it, asks to wait for its giver, or refuses it: a refused
//! piece leaves the lists and the player reads why (packRefusals.js refusedLine).
//!
//! Departure from the JS: wear (`ws`), changed pieces (`us`), pile givers, proofs and offers are not told from here,
//! and a counter's purchase is the shop shelf's own arrival (shelf.rs), so a piece marked bought is left to it.

use dfo_items::Item;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

/// PACK_WATCH_MS: how often the lists are read, in seconds.
pub const PACK_WATCH_S: f64 = 1.0;
/// ARRIVALS_MAX (pieceBookShape.js): the most arrivals one frame tells.
const ARRIVALS_MAX: usize = 16;
/// PACK_WAIT_READS, PACK_WAIT_TRIES: a piece its giver has not let go is asked again this many reads on, this often.
const WAIT_READS: u64 = 5;
const WAIT_TRIES: u32 = 72;
/// REALM_LETTER_TEMPLATE: a letter of credit is the purse's.
const LETTER_TEMPLATE: i64 = 275;
/// The lists a character holds in hand (packWatch.js listsOf).
const LISTS: [&str; 5] = ["items", "wagonItems", "bagItems", "furnishings", "otherItems"];

/// REFUSED_WHY (packRefusals.js).
fn why_of(no: &str) -> &'static str {
    match no {
        "law" => "The game does not make a piece like it.",
        "gold" => "You did not have the gold it costs.",
        "gone" => "It had already left your pack.",
        "changed" => "It changed after you put it down.",
        "wait" => "Its owner never let it go.",
        "kept" => "It comes back when the quest step that gives it is done.",
        _ => "The server does not know where it came from.",
    }
}

#[derive(Debug, Clone)]
pub enum Ask {
    /// A piece, by the save id it stands under.
    Piece(u64),
    /// A stacking kind, by its key, and the count told.
    Stack(String, i64),
}

/// The watch over one character's lists.
#[derive(Debug, Default)]
pub struct PackWatch {
    known: HashSet<String>,
    counts: HashMap<String, i64>,
    asked: HashSet<u64>,
    waits: HashMap<u64, (u32, u64)>,
    stack_waits: HashMap<String, (u32, u64)>,
    reads: u64,
    next_id: u64,
    last: f64,
    /// The frame in flight: its `q` and what each arrival stood for.
    pub pending: Option<(i64, HashMap<String, Ask>)>,
}

fn uid_of(it: &Value) -> Option<&str> {
    it["uid"].as_str().filter(|u| u.len() == 16 && u.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

fn is_purse(it: &Value) -> bool {
    let item = Item::from_value(it);
    item.as_ref().is_some_and(dfo_items::inventory::is_gold_pieces)
        || it["templateIndex"].as_i64() == Some(LETTER_TEMPLATE)
}

fn count_of(it: &Value) -> i64 {
    it["stackCount"].as_i64().filter(|n| *n > 0).unwrap_or(1)
}

/// pieceBook.js stacks: a stack past one, or a kind that stacks, worn or not.
fn stacks(it: &Value) -> bool {
    if count_of(it) > 1 {
        return true;
    }
    let mut bare = it.clone();
    if let Some(m) = bare.as_object_mut() {
        m.remove("equipSlot");
    }
    Item::from_value(&bare).is_some_and(|i| crate::itemart::rules().is_stackable(&i))
}

/// A field as JS's Array.join writes it.
fn js_text(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 1e21 => format!("{}", f as i64),
            Some(f) => format!("{f}"),
            None => n.to_string(),
        },
        other => other.to_string(),
    }
}

/// claimBook.js keyOf: a 53-bit hash of `kind` and `key`, in base 36.
pub fn key_of(kind: &str, key: &str) -> String {
    let (mut a, mut b) = (0xdeadbeef_u32, 0x41c6ce57_u32);
    for ch in format!("{kind}\n{key}").encode_utf16() {
        a = (a ^ ch as u32).wrapping_mul(2654435761);
        b = (b ^ ch as u32).wrapping_mul(1597334677);
    }
    a = (a ^ (a >> 16)).wrapping_mul(2246822507) ^ (b ^ (b >> 13)).wrapping_mul(3266489909);
    b = (b ^ (b >> 16)).wrapping_mul(2246822507) ^ (a ^ (a >> 13)).wrapping_mul(3266489909);
    let mut n = 4294967296_u64 * (2097151 & b) as u64 + a as u64;
    if n == 0 {
        return "0".into();
    }
    let mut out = Vec::new();
    while n > 0 {
        out.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// pieceBook.js stackKeyOf.
pub fn stack_key_of(it: &Value) -> String {
    let or0 = |k: &str| if it[k].is_null() { "0".to_string() } else { js_text(&it[k]) };
    let parts = [
        js_text(&it["group"]),
        js_text(&it["templateIndex"]),
        or0("material"),
        or0("message"),
        or0("potionRecipeKey"),
        js_text(&it["card"]),
    ];
    key_of("s", &parts.join("|"))
}

fn each(save: &Value) -> impl Iterator<Item = &Value> {
    LISTS.iter().filter_map(move |l| save[*l].as_array()).flatten().filter(|it| it.is_object() && !is_purse(it))
}

fn name_of(it: &Value) -> String {
    let name = Item::from_value(it).map(|i| crate::itemart::rules().item_long_name(&i, Default::default()));
    match name.filter(|n| !n.trim().is_empty()) {
        Some(n) => n.trim().to_string(),
        None => it["name"].as_str().filter(|n| !n.trim().is_empty()).unwrap_or("a piece").to_string(),
    }
}

/// packRefusals.js refusedLine.
fn refused_line(refused: &[(Value, i64, String)]) -> Option<String> {
    let (it, n, no) = refused.first()?;
    let what = if *n > 1 { format!("{} ({n})", name_of(it)) } else { name_of(it) };
    let and = match refused.len() - 1 {
        0 => String::new(),
        1 => " and one more piece".into(),
        m => format!(" and {m} more pieces"),
    };
    Some(format!("The server took back {what}{and}. {}", why_of(no)))
}

impl PackWatch {
    /// The lists as they stand, taken as what the home holds (packWatch.js rebase).
    pub fn new(save: &Value) -> PackWatch {
        let mut w = PackWatch::default();
        w.rebase(save);
        w
    }

    pub fn rebase(&mut self, save: &Value) {
        self.known.clear();
        self.counts.clear();
        for it in each(save) {
            if stacks(it) {
                *self.counts.entry(stack_key_of(it)).or_default() += count_of(it);
            } else if let Some(u) = uid_of(it) {
                self.known.insert(u.to_string());
            }
        }
    }

    fn id(&mut self) -> String {
        self.next_id += 1;
        format!("{:016x}", self.next_id.wrapping_mul(0x9e3779b97f4a7c15))
    }

    /// Whether a read is due at `now`.
    pub fn due(&mut self, now: f64) -> bool {
        if self.pending.is_some() || now - self.last < PACK_WATCH_S {
            return false;
        }
        self.last = now;
        true
    }

    /// One read (packRead): the arrivals to tell, or None, with what each stands for kept until the answer.
    pub fn read(&mut self, save: &Value) -> Option<(Value, HashMap<String, Ask>)> {
        self.reads += 1;
        let (mut as_, mut asks) = (Vec::new(), HashMap::new());
        let mut now: Vec<(String, i64, Value)> = Vec::new();
        for it in each(save) {
            if stacks(it) {
                let k = stack_key_of(it);
                match now.iter_mut().find(|(n, ..)| *n == k) {
                    Some(e) => e.1 += count_of(it),
                    None => now.push((k, count_of(it), it.clone())),
                }
                continue;
            }
            if uid_of(it).is_some_and(|u| self.known.contains(u)) || it["counterBought"] == json!(true) {
                continue;
            }
            let Some(sid) = it["id"].as_u64() else { continue };
            if self.asked.contains(&sid) || as_.len() >= ARRIVALS_MAX {
                continue;
            }
            if self.waits.get(&sid).is_some_and(|w| w.1 > self.reads) {
                continue;
            }
            let i = self.id();
            self.asked.insert(sid);
            asks.insert(i.clone(), Ask::Piece(sid));
            let k = if it["questKey"].is_string() { "quest" } else { "find" };
            as_.push(json!({ "i": i, "k": k, "it": it }));
        }
        for (k, n, it) in &now {
            let had = self.counts.get(k).copied().unwrap_or(0);
            if *n <= had {
                self.counts.insert(k.clone(), *n);
                continue;
            }
            if it["counterBought"] == json!(true) || as_.len() >= ARRIVALS_MAX {
                continue;
            }
            if self.stack_waits.get(k).is_some_and(|w| w.1 > self.reads) {
                continue;
            }
            let i = self.id();
            asks.insert(i.clone(), Ask::Stack(k.clone(), *n));
            let mut one = it.clone();
            one["stackCount"] = json!(1);
            let kind = if it["questKey"].is_string() { "quest" } else { "find" };
            as_.push(json!({ "i": i, "k": kind, "it": one, "n": n }));
        }
        self.counts.retain(|k, _| now.iter().any(|(n, ..)| n == k));
        if as_.is_empty() {
            return None;
        }
        Some((json!(as_), asks))
    }

    /// The frame did not go: the same pieces are asked again at the next read.
    pub fn unsent(&mut self, asks: &HashMap<String, Ask>) {
        for a in asks.values() {
            if let Ask::Piece(sid) = a {
                self.asked.remove(sid);
            }
        }
    }

    /// The home's answer (`packed`): uids set, refused pieces taken out. The line to say, if any, and whether the
    /// lists changed.
    pub fn answer(
        &mut self,
        asks: HashMap<String, Ask>,
        f: Option<&Value>,
        save: &mut Value,
    ) -> (Option<String>, bool) {
        let Some(rs) = f.filter(|f| f["ok"] == json!(true)).and_then(|f| f["rs"].as_array()).cloned() else {
            self.unsent(&asks);
            return (None, false);
        };
        let mut refused: Vec<(Value, i64, String)> = Vec::new();
        let mut changed = false;
        for a in &rs {
            let Some(ask) = a["i"].as_str().and_then(|i| asks.get(i)) else { continue };
            let no = a["no"].as_str();
            match ask {
                Ask::Stack(k, n) => {
                    let tries = self.stack_waits.get(k).map_or(0, |w| w.0);
                    if no == Some("wait") && tries < WAIT_TRIES {
                        self.stack_waits.insert(k.clone(), (tries + 1, self.reads + WAIT_READS));
                        continue;
                    }
                    self.stack_waits.remove(k);
                    let most = a["most"].as_i64();
                    if let (Some(no), Some(most)) = (no, most) {
                        if *n > most {
                            let it = each(save).find(|it| stacks(it) && stack_key_of(it) == *k).cloned();
                            refused.push((it.unwrap_or(Value::Null), n - most, no.to_string()));
                        }
                        changed |= held_to(save, k, most);
                    }
                    self.counts.insert(k.clone(), if no.is_some() { most.unwrap_or(0).max(0) } else { *n });
                }
                Ask::Piece(sid) => {
                    if let Some(u) = uid_of(a).map(str::to_string) {
                        if let Some(it) = find_mut(save, *sid) {
                            it["uid"] = json!(u);
                        }
                        self.known.insert(u);
                        self.waits.remove(sid);
                    } else if a["has"].as_bool() == Some(true) {
                        if let Some(u) = find_mut(save, *sid).and_then(|it| uid_of(it).map(str::to_string)) {
                            self.known.insert(u);
                        }
                    } else if no == Some("wait") && self.waits.get(sid).map_or(0, |w| w.0) < WAIT_TRIES {
                        let tries = self.waits.get(sid).map_or(0, |w| w.0);
                        self.waits.insert(*sid, (tries + 1, self.reads + WAIT_READS));
                        self.asked.remove(sid);
                    } else if let Some(no) = no {
                        for l in LISTS {
                            if let Some(list) = save[l].as_array_mut() {
                                if let Some(at) = list.iter().position(|it| it["id"].as_u64() == Some(*sid)) {
                                    refused.push((list.remove(at), 1, no.to_string()));
                                    changed = true;
                                }
                            }
                        }
                        self.waits.remove(sid);
                    }
                }
            }
        }
        (refused_line(&refused), changed)
    }
}

fn find_mut(save: &mut Value, sid: u64) -> Option<&mut Value> {
    let mut found = None;
    for l in LISTS {
        if let Some(i) = save[l].as_array().and_then(|a| a.iter().position(|it| it["id"].as_u64() == Some(sid))) {
            found = Some((l, i));
            break;
        }
    }
    let (l, i) = found?;
    save[l].as_array_mut()?.get_mut(i)
}

/// packWatch.js heldTo: a stacking kind cut to `most` across the lists, from the last record back.
fn held_to(save: &mut Value, key: &str, most: i64) -> bool {
    let mine = |it: &Value| it.is_object() && !is_purse(it) && stacks(it) && stack_key_of(it) == key;
    let mut over: i64 = each(save).filter(|it| mine(it)).map(count_of).sum::<i64>() - most;
    let mut cut = false;
    for l in LISTS.iter().rev() {
        let Some(list) = save[*l].as_array_mut() else { continue };
        let mut i = list.len();
        while i > 0 && over > 0 {
            i -= 1;
            if !mine(&list[i]) {
                continue;
            }
            let have = count_of(&list[i]);
            let take = have.min(over);
            over -= take;
            cut = true;
            if take >= have {
                list.remove(i);
            } else {
                list[i]["stackCount"] = json!(have - take);
            }
        }
    }
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stack_key_is_the_homes_hash() {
        // claimBook.js keyOf('s', 'Weapons|131|0|0|0|') as node computes it
        let k = key_of("s", "Weapons|131|0|0|0|");
        assert_eq!(k, "1530rngowqu");
        assert_eq!(stack_key_of(&json!({ "group": "Weapons", "templateIndex": 131 })), k);
    }

    #[test]
    fn a_new_piece_is_told_and_its_uid_kept_or_its_refusal_taken_out() {
        let mut save =
            json!({ "items": [{ "id": 1, "uid": "00000000000000a1", "group": "Armor", "templateIndex": 103 }] });
        let mut w = PackWatch::new(&save);
        assert!(w.read(&save).is_none());
        save["items"].as_array_mut().unwrap().push(json!({ "id": 2, "group": "Armor", "templateIndex": 104 }));
        save["items"].as_array_mut().unwrap().push(json!({ "id": 3, "group": "Armor", "templateIndex": 105 }));
        let (as_, asks) = w.read(&save).unwrap();
        assert_eq!(as_.as_array().unwrap().len(), 2);
        let i2 = asks.iter().find(|(_, a)| matches!(a, Ask::Piece(2))).unwrap().0.clone();
        let i3 = asks.iter().find(|(_, a)| matches!(a, Ask::Piece(3))).unwrap().0.clone();
        let f = json!({ "ok": true, "rs": [{ "i": i2, "uid": "00000000000000b2" }, { "i": i3, "no": "law" }] });
        let (line, changed) = w.answer(asks, Some(&f), &mut save);
        assert!(changed);
        assert!(line.unwrap().ends_with("The game does not make a piece like it."));
        assert_eq!(save["items"].as_array().unwrap().len(), 2);
        assert_eq!(save["items"][1]["uid"], json!("00000000000000b2"));
        assert!(w.read(&save).is_none());
    }
}
