//! The spoils book's reads and moves (`src/net/realm/spoilBook.js`): a receipt's id and frame, a pool's terms, the
//! level and slots of a roll, and the book tidied, told kills, a Tribute claim, a roll taken, what a page is shown and
//! the gold and piece claims answered. The book's shape (`spoilBookOf`) and its kill rows are dfo-rulesc's
//! (`net::realm::spoil_book`); this module builds on them. The home runs these on its own save; the page reads the
//! same book to show what a receipt holds.

use serde_json::{json, Map, Value};

use dfo_items::js::key_of;
use dfo_items::piece::{count_of, print_of, stack_key_of};
use dfo_items::{Item, ItemRules};
use dfo_motor::jsmath;
use dfo_rulesc::net::realm::site_terms::{site_terms_ok, SITE_POOLS};
use dfo_rulesc::net::realm::spoil_book::{
    kill_day_at, kill_rows_heard, kill_rows_live, kill_rows_spent, spoil_book_of, KillRow, SPOIL_EARNED,
    SPOIL_LEVEL_MOST, SPOIL_OPEN_MAX, SPOIL_POOLS, SPOIL_RECEIPT_MAX, SPOIL_SLOTS_MAX,
};
use dfo_rulesc::net::v::{is_int, is_safe, len16, n, num, rec};

/// `SPOIL_TOLD`: the kinds of a roll's things that are told, never paid.
pub const SPOIL_TOLD: [&str; 2] = ["fate", "unit"];
/// The most a hint of an earned pool names.
const HINT_MOST: f64 = 1_000_000.0;

fn count(v: Option<&Value>) -> bool {
    is_safe(v) && n(v).is_some_and(|x| x >= 0.0)
}

/// `spoilIdOf(pool, receipt)`: the receipt's id, its pool and signed body hashed.
pub fn spoil_id_of(pool: &str, receipt: &str) -> String {
    let body = receipt.split('.').nth(1).unwrap_or("");
    key_of("spoil", &format!("{pool}\n{body}"))
}

fn hints_ok(w: &Value) -> bool {
    w.as_object().is_some_and(|o| {
        o.len() <= 4 && o.values().all(|v| count(Some(v)) && v.as_f64().is_some_and(|x| x <= HINT_MOST))
    })
}

/// `spoilFrameOk(m)`: whether `m` asks a receipt's spoils.
pub fn spoil_frame_ok(m: &Value) -> bool {
    let Some(o) = m.as_object() else { return false };
    let pool = o.get("p").and_then(Value::as_str);
    let r_ok = o.get("r").and_then(Value::as_str).is_some_and(|r| (1..=SPOIL_RECEIPT_MAX).contains(&len16(r)));
    let hd_ok = match o.get("hd") {
        None => true,
        Some(v) => v.as_f64().is_some_and(|x| x == 0.0 || x == 1.0),
    };
    let w_ok = o.get("w").is_none_or(|w| pool.is_some_and(|p| SPOIL_EARNED.contains(&p)) && hints_ok(w));
    let tm_ok = o
        .get("tm")
        .is_none_or(|tm| pool.is_some_and(|p| SITE_POOLS.contains(&p)) && site_terms_ok(o.get("p"), Some(tm)));
    count(o.get("q")) && pool.is_some_and(|p| SPOIL_POOLS.contains(&p)) && r_ok && hd_ok && w_ok && tm_ok
}

/// `x >>> 0` for a safe integer.
fn uint32(x: f64) -> f64 {
    x.rem_euclid(4_294_967_296.0)
}

/// `spoilTermsOf(pool, c, page)`: `{ seed, cap, terms }` a pool's roll is asked by, or None.
pub fn spoil_terms_of(pool: &str, c: &Value, page_hd: Option<&Value>) -> Option<Value> {
    let o = c.as_object()?;
    if !is_safe(o.get("c")) {
        return None;
    }
    let l = o.get("l");
    let cap = if is_safe(l) && n(l).is_some_and(|x| x >= 1.0) {
        num(jsmath::min(n(l).unwrap_or(1.0), SPOIL_LEVEL_MOST))
    } else {
        Value::Null
    };
    let seed = uint32(n(o.get("c")).unwrap_or(0.0));
    let mut t = Map::new();
    let copy = |t: &mut Map<String, Value>, to: &str, v: Option<&Value>| {
        if let Some(v) = v {
            t.insert(to.into(), v.clone());
        }
    };
    let one = |v: Option<&Value>| v.and_then(Value::as_f64) == Some(1.0);
    match pool {
        "gate" => {
            copy(&mut t, "x", o.get("x"));
            if one(o.get("r")) {
                t.insert("r".into(), json!(1));
            }
            if is_int(o.get("p")) && n(o.get("p")).is_some_and(|x| x > 0.0) {
                t.insert("p".into(), o["p"].clone());
            }
        }
        "raid" => {
            copy(&mut t, "y", o.get("y"));
            t.insert("hd".into(), json!(if one(page_hd) { 1 } else { 0 }));
        }
        "staff" => copy(&mut t, "r", o.get("r")),
        "dragon" | "serpent" => copy(&mut t, "x", o.get("x")),
        "star" => {
            let sf = o.get("sf")?.as_array()?;
            copy(&mut t, "n", sf.first());
            copy(&mut t, "k", sf.get(1));
        }
        "ketch" | "sd" => {}
        "tithe" if is_safe(o.get("td")) => {}
        "delve" => {
            let w = o.get("w").filter(|w| w.is_string())?;
            t.insert("w".into(), w.clone());
            t.insert("t".into(), json!(if one(o.get("t")) { 1 } else { 0 }));
        }
        _ => return None,
    }
    Some(json!({ "seed": seed, "cap": cap, "terms": t }))
}

/// `spoilLevelOf(held, cap)`: the home's level, never past what the receipt allows. `held` is `Number(held)`.
pub fn spoil_level_of(held: f64, cap: Option<f64>) -> f64 {
    let h = if held.is_nan() || held == 0.0 { 1.0 } else { held };
    let m = jsmath::min(jsmath::min(jsmath::floor(h), cap.unwrap_or(SPOIL_LEVEL_MOST)), SPOIL_LEVEL_MOST);
    jsmath::max(1.0, m)
}

fn item(v: &Value) -> Item {
    Item(v.as_object().cloned().unwrap_or_default())
}

/// `spoilSlotsOf(list)`: the slots of a rolled list, in its order.
pub fn spoil_slots_of(rules: &ItemRules, list: &[Value]) -> Vec<Value> {
    list.iter()
        .take(SPOIL_SLOTS_MAX)
        .map(|p| {
            let kind = p.get("kind").and_then(Value::as_str);
            if kind == Some("gold") {
                let g = p.get("gold");
                return if is_safe(g) && n(g).is_some_and(|x| x > 0.0) { json!(["g", g]) } else { json!(0) };
            }
            let Some(it) = p.get("item").filter(|it| it.is_object()) else { return json!(0) };
            if kind != Some("item") {
                return json!(0);
            }
            let it = item(it);
            if rules.piece_stacks(&it) {
                json!([format!("s:{}", stack_key_of(&it)), num(count_of(&it))])
            } else {
                json!([format!("p:{}", print_of(&it)), 1])
            }
        })
        .collect()
}

fn list<'a>(b: Option<&'a Value>, k: &str) -> Vec<&'a Value> {
    b.and_then(|b| b.get(k)).and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default()
}

/// `spoilOpen(book, id)`: the open receipt `id`, or None.
pub fn spoil_open<'a>(book: Option<&'a Value>, id: &str) -> Option<&'a Value> {
    list(book, "o").into_iter().find(|e| e[0].as_str() == Some(id))
}

/// `spoilDone(book, id)`: whether receipt `id` was rolled and is spent.
pub fn spoil_done(book: Option<&Value>, id: &str) -> bool {
    list(book, "d").into_iter().any(|e| e[0].as_str() == Some(id))
}

fn kills_of(b: Option<&Value>) -> Vec<KillRow> {
    list(b, "k").into_iter().map(|r| [0, 1, 2, 3].map(|i| r.get(i).and_then(Value::as_f64).unwrap_or(0.0))).collect()
}

fn kills_json(rows: &[KillRow]) -> Value {
    Value::Array(rows.iter().map(|r| Value::Array(r.iter().map(|x| num(*x)).collect())).collect())
}

/// A book object from its parts, the absent ones left out (as JS's `undefined` fields are).
fn book_from(parts: &[(&str, Option<Value>)]) -> Value {
    let mut m = Map::new();
    for (k, v) in parts {
        if let Some(v) = v {
            m.insert((*k).into(), v.clone());
        }
    }
    Value::Object(m)
}

fn field(b: Option<&Value>, k: &str) -> Option<Value> {
    b.and_then(|b| b.get(k)).cloned()
}

fn empty_slots(e: &Value) -> bool {
    e[3].as_array().is_some_and(|s| s.iter().all(|x| x.as_f64() == Some(0.0)))
}

/// `spoilsTidied(book, nowS)`: what lapsed gone, and an open receipt with nothing left moved to the spent.
pub fn spoils_tidied(book: Option<&Value>, now_s: f64) -> Option<Value> {
    let b = spoil_book_of(book);
    let b = b.as_ref();
    let open: Vec<&Value> = list(b, "o").into_iter().filter(|e| e[1].as_f64().is_some_and(|t| t > now_s)).collect();
    let (empty, kept): (Vec<&Value>, Vec<&Value>) = open.iter().partition(|e| empty_slots(e));
    let mut done: Vec<Value> =
        list(b, "d").into_iter().filter(|e| e[1].as_f64().is_some_and(|t| t > now_s)).cloned().collect();
    done.extend(empty.iter().map(|e| json!([e[0], e[1]])));
    let kills = kill_rows_live(&kills_of(b), kill_day_at(now_s * 1000.0));
    let sites: Vec<Value> = list(b, "st").into_iter().filter(|s| kept.iter().any(|o| o[0] == s[0])).cloned().collect();
    spoil_book_of(Some(&book_from(&[
        ("o", Some(Value::Array(kept.into_iter().cloned().collect()))),
        ("d", Some(Value::Array(done))),
        ("k", Some(kills_json(&kills))),
        ("tp", field(b, "tp")),
        ("er", field(b, "er")),
        ("rc", field(b, "rc")),
        ("st", Some(Value::Array(sites))),
    ])))
}

/// `spoilKillsHeard(book, kills, nowS, tribute)`: the kills told kept, with `tribute` their Tribute gold beside them.
pub fn spoil_kills_heard(book: Option<&Value>, kills: &[Value], now_s: f64, tribute: bool) -> Option<Value> {
    let b = spoil_book_of(book);
    let fair: Vec<Value> = kills.iter().filter(|ev| count(ev.get("t")) && count(ev.get("l"))).cloned().collect();
    let tg: f64 = if tribute {
        fair.iter().map(|ev| if count(ev.get("tg")) { n(ev.get("tg")).unwrap_or(0.0) } else { 0.0 }).sum()
    } else {
        0.0
    };
    let mut o = b.and_then(|b| b.as_object().cloned()).unwrap_or_default();
    let rows = kill_rows_heard(&kills_of(Some(&Value::Object(o.clone()))), &fair, now_s * 1000.0);
    o.insert("k".into(), kills_json(&rows));
    let tp = n(o.get("tp")).unwrap_or(0.0) + tg;
    o.insert("tp".into(), num(tp));
    spoil_book_of(Some(&Value::Object(o)))
}

/// `spoilTributeAsked(book, c)`: as much of `c` as the gold told holds, spent now. Answers `(book, left)`.
pub fn spoil_tribute_asked(book: Option<&Value>, c: f64) -> (Option<Value>, f64) {
    let mut o = spoil_book_of(book).and_then(|b| b.as_object().cloned()).unwrap_or_default();
    let tp = n(o.get("tp")).unwrap_or(0.0);
    let left = jsmath::min(jsmath::max(0.0, jsmath::floor(c)), tp);
    o.insert("tp".into(), num(tp - left));
    (spoil_book_of(Some(&Value::Object(o))), left)
}

/// `spoilKillsSpent(book, spent)`: the kills a reward spent gone.
pub fn spoil_kills_spent(book: Option<&Value>, spent: Option<&Value>) -> Option<Value> {
    let mut o = spoil_book_of(book).and_then(|b| b.as_object().cloned()).unwrap_or_default();
    let rows = kill_rows_spent(&kills_of(Some(&Value::Object(o.clone()))), spent);
    o.insert("k".into(), kills_json(&rows));
    spoil_book_of(Some(&Value::Object(o)))
}

/// `spoilTaken(book, { id, until, level, slots }, nowS)`: receipt `id` rolled; the oldest open receipt past
/// SPOIL_OPEN_MAX kept as spent.
pub fn spoil_taken(
    book: Option<&Value>,
    id: &str,
    until: f64,
    level: f64,
    slots: &[Value],
    now_s: f64,
) -> Option<Value> {
    let b = spoils_tidied(book, now_s);
    let b = b.as_ref();
    let mut open: Vec<Value> = list(b, "o").into_iter().cloned().collect();
    open.push(json!([id, num(until), num(level), slots]));
    let over = open.len().saturating_sub(SPOIL_OPEN_MAX);
    let mut done: Vec<Value> = list(b, "d").into_iter().cloned().collect();
    done.extend(open[..over].iter().map(|e| json!([e[0], e[1]])));
    let next = book_from(&[
        ("o", Some(Value::Array(open[over..].to_vec()))),
        ("d", Some(Value::Array(done))),
        ("k", field(b, "k")),
        ("tp", field(b, "tp")),
        ("er", field(b, "er")),
        ("rc", field(b, "rc")),
        ("st", field(b, "st")),
    ]);
    spoils_tidied(Some(&next), now_s)
}

/// `spoilGoldKey(id, i)`: the key a page claims a roll's gold by.
pub fn spoil_gold_key(id: &str, i: usize) -> String {
    format!("{id}.{i}")
}

/// `spoilShown(list, entry)`: each thing of the roll whose slot is not spent, the gold keyed to its slot, and what is
/// only told.
pub fn spoil_shown(list: &[Value], entry: &Value) -> Vec<Value> {
    let id = entry[0].as_str().map_or_else(|| dfo_items::js::value_to_string(&entry[0]), str::to_owned);
    let slots = entry[3].as_array();
    list.iter()
        .take(SPOIL_SLOTS_MAX)
        .enumerate()
        .filter_map(|(i, p)| {
            let kind = p.get("kind").and_then(Value::as_str);
            let spent = slots.and_then(|s| s.get(i)).is_some_and(|s| s.as_f64() == Some(0.0));
            if spent && !kind.is_some_and(|k| SPOIL_TOLD.contains(&k)) {
                return None;
            }
            if kind == Some("gold") {
                let mut o = p.as_object().cloned().unwrap_or_default();
                o.insert("key".into(), Value::String(spoil_gold_key(&id, i)));
                return Some(Value::Object(o));
            }
            Some(p.clone())
        })
        .collect()
}

/// `/^([0-9a-z]{1,11})\.(\d{1,2})$/`.
fn gold_key(key: &str) -> Option<(&str, usize)> {
    let (id, i) = key.split_once('.')?;
    let id_ok = (1..=11).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase());
    let i_ok = (1..=2).contains(&i.len()) && i.bytes().all(|b| b.is_ascii_digit());
    (id_ok && i_ok).then(|| (id, i.parse().unwrap_or(usize::MAX)))
}

fn open_mut<'a>(b: &'a mut Value, id: &str) -> Option<&'a mut Vec<Value>> {
    b.get_mut("o")?.as_array_mut()?.iter_mut().find(|e| e[0].as_str() == Some(id))?.get_mut(3)?.as_array_mut()
}

/// `spoilGoldAsked(book, key)`: the coin `key`'s slot holds, spent now, or 0. Answers `(book, left)`.
pub fn spoil_gold_asked(book: Option<&Value>, key: &Value) -> (Option<Value>, f64) {
    let mut b = spoil_book_of(book);
    let Some((id, i)) = key.as_str().and_then(gold_key) else { return (b, 0.0) };
    let Some(slots) = b.as_mut().and_then(|b| open_mut(b, id)) else { return (b, 0.0) };
    let gold = slots.get(i).filter(|s| s[0].as_str() == Some("g")).map(|s| s[1].as_f64().unwrap_or(0.0));
    match gold {
        Some(g) => {
            slots[i] = json!(0);
            (spoil_book_of(b.as_ref()), g)
        }
        None => (b, 0.0),
    }
}

/// `spoilPieceAsked(book, it, need, only)`: the open slots a piece arriving answers, spent now. Answers `(book, n)`.
pub fn spoil_piece_asked(
    rules: &ItemRules,
    book: Option<&Value>,
    it: &Value,
    need: f64,
    only: Option<&str>,
) -> (Option<Value>, f64) {
    let mut b = spoil_book_of(book);
    let Some(bv) = b.as_mut().filter(|_| rec(Some(it)).is_some() && need > 0.0) else { return (b, 0.0) };
    let piece = item(it);
    let stacks = rules.piece_stacks(&piece);
    let key = if stacks { format!("s:{}", stack_key_of(&piece)) } else { format!("p:{}", print_of(&piece)) };
    let mut got = 0.0;
    let opens = bv.get_mut("o").and_then(Value::as_array_mut);
    'all: for e in opens.into_iter().flatten() {
        let mine = only.is_none_or(|o| e[0].as_str() == Some(o));
        let Some(slots) = e.get_mut(3).and_then(Value::as_array_mut) else { continue };
        for s in slots.iter_mut() {
            if got >= need || s.as_f64() == Some(0.0) || s[0].as_str() != Some(key.as_str()) || !mine {
                continue;
            }
            got += s[1].as_f64().unwrap_or(0.0);
            *s = json!(0);
            if !stacks {
                got = 1.0;
                break 'all;
            }
        }
    }
    if got > 0.0 {
        (spoil_book_of(b.as_ref()), got)
    } else {
        (b, 0.0)
    }
}
