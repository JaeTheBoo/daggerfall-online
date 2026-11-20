//! The quest book's reading (net/realm/questBook.js): a stored book made whole (`questBookOf`, every take checked
//! field by field), quest keys, and the steps and gold a take holds. The book's moves (a take, a kill, a payment, an
//! ending) are the character home's and the judge's; the page reads the book the home answers, so only the reads
//! questKept.js and the page need are here.

use std::collections::HashSet;

use serde_json::{json, Map, Value};

use dfo_rulesc::js::value_to_string;

/// The roll number of a take made before the home kept quests (`QUEST_OLD`).
pub const QUEST_OLD: f64 = -1.0;
pub const QUEST_TAKES_MAX: usize = 32;
pub const QUEST_DONE_MAX: usize = 64;
pub const QUEST_ITEMS_MAX: usize = 32;
pub const QUEST_WON_MAX: usize = 16;
pub const QUEST_NAMED_MAX: usize = 64;
pub const QUEST_WATCHED_MAX: usize = 64;
pub const QUEST_FOES_MAX: usize = 8;
pub const STEPS_TERMS_MAX: usize = 8;
pub const STEPS_ATOMS_MAX: usize = 6;
pub const QUEST_GOLD_MOST: f64 = 1_000_000.0;
pub const QUEST_GOLD_FACTOR: f64 = 1.0;
pub const QUEST_REGARD_MOST: f64 = 100.0;
pub const QUEST_LEGAL_MOST: f64 = 1000.0;
const ROOM_MAX: usize = 160;

fn word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// A regex `test` over `^[set]{1,max}$`, on the value as JS's `String(v)` gives it (undefined is "undefined").
fn re_test(v: Option<&Value>, max: usize, extra: &[u8]) -> bool {
    let s = v.map_or_else(|| "undefined".to_string(), value_to_string);
    let b = s.as_bytes();
    !b.is_empty() && s.chars().count() <= max && b.iter().all(|&c| word(c) || extra.contains(&c))
}
/// `QUEST_NAME_RE`: `^[\w$-]{1,48}$`.
fn name_ok(v: Option<&Value>) -> bool {
    re_test(v, 48, b"$-")
}
/// `QUEST_SYMBOL_RE`: `^[\w.-]{1,48}$`.
fn symbol_ok(v: Option<&Value>) -> bool {
    re_test(v, 48, b".-")
}
/// `QUEST_SEED_RE` and the kept ids: sixteen lower-case hex digits.
fn hex16(v: Option<&Value>) -> bool {
    let s = v.map_or_else(|| "undefined".to_string(), value_to_string);
    s.len() == 16 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}
/// `WATCHED_RE`: `^[\w$-]{1,48}\|[\w-]{1,48}$`.
fn watched_ok(s: &str) -> bool {
    let Some((a, b)) = s.split_once('|') else { return false };
    let a_ok = !a.is_empty() && a.chars().count() <= 48 && a.bytes().all(|c| word(c) || c == b'$' || c == b'-');
    let b_ok = !b.is_empty() && b.chars().count() <= 48 && b.bytes().all(|c| word(c) || c == b'-');
    a_ok && b_ok
}

fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.trunc() == *x && x.abs() <= 9007199254740991.0)
}
fn count(v: Option<&Value>) -> bool {
    safe_int(v).is_some_and(|x| x >= 0.0)
}
fn within(v: Option<&Value>, most: f64) -> bool {
    safe_int(v).is_some_and(|x| x >= 0.0 && x <= most)
}
fn record(v: Option<&Value>) -> Option<&Map<String, Value>> {
    v.and_then(Value::as_object)
}
fn list(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
fn js_len(v: &Value) -> usize {
    v.as_str().map_or(0, dfo_rulesc::js::utf16_len)
}
fn regard_ok(v: Option<&Value>) -> bool {
    safe_int(v).is_some_and(|x| x != 0.0 && x.abs() <= QUEST_REGARD_MOST)
}
fn legal_ok(v: Option<&Value>) -> bool {
    safe_int(v).is_some_and(|x| x != 0.0 && x.abs() <= QUEST_LEGAL_MOST)
}
fn triple(e: &Value) -> Option<&[Value]> {
    e.as_array().map(Vec::as_slice).filter(|a| a.len() == 3)
}
fn pair(e: &Value) -> Option<&[Value]> {
    e.as_array().map(Vec::as_slice).filter(|a| a.len() == 2)
}
fn kept<'a>(v: Option<&'a Value>, ok: impl Fn(&[Value]) -> bool, most: usize) -> Vec<Value> {
    list(v)
        .iter()
        .filter(|e| e.as_array().is_some_and(|a| ok(a)))
        .take(most)
        .map(|e| Value::Array(e.as_array().map(|a| a.to_vec()).unwrap_or_default()))
        .collect()
}

/// `questKeyOf(s, n, sym)`.
pub fn quest_key_of(s: &str, n: f64, sym: &str) -> String {
    format!("{s}|{}|{sym}", dfo_rulesc::js::number_to_string(n))
}

/// A quest key's parts (`questKeyParts`).
#[derive(Clone, Debug, PartialEq)]
pub struct KeyParts {
    pub s: String,
    pub n: f64,
    pub sym: String,
}

/// `questKeyParts(key)`: `^([\w$-]{1,48})\|(-?\d{1,9})\|([\w$*-]{1,48})$`, or None.
pub fn quest_key_parts(key: Option<&Value>) -> Option<KeyParts> {
    let k = key?.as_str()?;
    let mut it = k.splitn(3, '|');
    let (s, n, sym) = (it.next()?, it.next()?, it.next()?);
    let set =
        |x: &str, extra: &[u8]| !x.is_empty() && x.len() <= 48 && x.bytes().all(|c| word(c) || extra.contains(&c));
    let digits = n.strip_prefix('-').unwrap_or(n);
    let n_ok = (1..=9).contains(&digits.len()) && digits.bytes().all(|c| c.is_ascii_digit());
    (set(s, b"$-") && n_ok && set(sym, b"$*-")).then(|| KeyParts {
        s: s.into(),
        n: n.parse().unwrap_or(f64::NAN),
        sym: sym.into(),
    })
}

/// `publicRoom(room)`: a private copy's room key as the world's own.
pub fn public_room(room: &str) -> &str {
    // the instance tail: ".i" + 16 hex + "." + 8 hex
    let b = room.as_bytes();
    let hex = |s: &[u8]| s.iter().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'));
    if b.len() >= 27 {
        let t = &b[b.len() - 27..];
        if t[0] == b'.' && t[1] == b'i' && hex(&t[2..18]) && t[18] == b'.' && hex(&t[19..]) {
            return &room[..room.len() - 27];
        }
    }
    room
}

/// `seatedAt(rooms, tr)`: true where the take names no room.
pub fn seated_at(rooms: &[&str], tr: Option<&str>) -> bool {
    match tr.filter(|t| !t.is_empty()) {
        None => true,
        Some(tr) => rooms.iter().any(|r| public_room(r) == public_room(tr)),
    }
}

fn atom_ok(a: &str) -> bool {
    let b = a.as_bytes();
    let digits = |s: &str, lo: usize, hi: usize| (lo..=hi).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_digit());
    match a {
        "q" | "b" | "r" | "d" => true,
        _ if b.first() == Some(&b'k') => digits(&a[1..], 1, 5),
        _ if a.starts_with("i:") => {
            let r = &a[2..];
            (1..=48).contains(&r.len()) && r.bytes().all(|c| word(c) || matches!(c, b'$' | b'.' | b'-'))
        }
        _ if a.starts_with("h:") => {
            let p: Vec<&str> = a[2..].split('.').collect();
            p.len() == 3 && digits(p[0], 1, 3) && digits(p[1], 1, 5) && digits(p[2], 1, 5)
        }
        _ => false,
    }
}

/// `stepsOf(v)`: a reward's steps, or None.
pub fn steps_of(v: Option<&Value>) -> Option<Value> {
    let v = v?.as_array()?;
    if v.is_empty() || v.len() > STEPS_TERMS_MAX {
        return None;
    }
    for t in v {
        let t = t.as_array()?;
        if t.len() > STEPS_ATOMS_MAX || !t.iter().all(|a| a.as_str().is_some_and(atom_ok)) {
            return None;
        }
    }
    Some(Value::Array(v.clone()))
}

fn steps_book_of(v: Option<&Value>) -> Option<Map<String, Value>> {
    let o = record(v)?;
    let out: Map<String, Value> = o
        .iter()
        .filter(|(sym, _)| name_ok(Some(&Value::String((*sym).clone()))))
        .take(QUEST_ITEMS_MAX)
        .filter_map(|(sym, st)| steps_of(Some(st)).map(|s| (sym.clone(), s)))
        .collect();
    (!out.is_empty()).then_some(out)
}

fn foes_of(v: Option<&Value>) -> Vec<Value> {
    let mut seen = Vec::<f64>::new();
    for t in list(v) {
        if within(Some(t), 65_535.0) {
            let x = t.as_f64().unwrap_or(f64::NAN);
            if !seen.contains(&x) {
                seen.push(x);
            }
        }
    }
    seen.into_iter().take(QUEST_FOES_MAX).map(|x| json!(x)).collect()
}

fn take_of(v: &Value) -> Option<Map<String, Value>> {
    let o = v.as_object()?;
    if !name_ok(o.get("s")) || !safe_int(o.get("n")).is_some_and(|n| n >= QUEST_OLD) || !count(o.get("at")) {
        return None;
    }
    let mut out = Map::new();
    for k in ["s", "n", "at"] {
        if let Some(x) = o.get(k) {
            out.insert(k.into(), x.clone());
        }
    }
    let g = kept(
        o.get("g"),
        |e| e.len() == 3 && name_ok(Some(&e[0])) && within(Some(&e[1]), QUEST_GOLD_MOST) && count(Some(&e[2])),
        QUEST_ITEMS_MAX,
    );
    let p = kept(
        o.get("p"),
        |e| {
            e.len() == 3
                && name_ok(Some(&e[0]))
                && e[1].is_string()
                && js_len(&e[1]) <= 24
                && within(Some(&e[2]), 65_535.0)
        },
        QUEST_ITEMS_MAX,
    );
    let r = kept(
        o.get("r"),
        |e| e.len() == 3 && symbol_ok(Some(&e[0])) && regard_ok(Some(&e[1])) && within(Some(&e[2]), 1000.0),
        QUEST_ITEMS_MAX,
    );
    let lg =
        kept(o.get("lg"), |e| e.len() == 2 && legal_ok(Some(&e[0])) && within(Some(&e[1]), 1000.0), QUEST_ITEMS_MAX);
    let pk = kept(
        o.get("pk"),
        |e| {
            e.len() == 3
                && name_ok(Some(&e[0]))
                && (e[1].as_f64() == Some(0.0) || e[1].as_f64() == Some(1.0))
                && safe_int(Some(&e[2])).is_some_and(|w| (-1.0..=1_000_000.0).contains(&w))
        },
        QUEST_ITEMS_MAX,
    );
    let lk = kept(
        o.get("lk"),
        |e| {
            e.len() == 2
                && legal_ok(Some(&e[0]))
                && e[0].as_f64().is_some_and(|x| x > 0.0)
                && e[1].is_string()
                && js_len(&e[1]) > 0
                && js_len(&e[1]) <= ROOM_MAX
        },
        QUEST_ITEMS_MAX,
    );
    let put = |out: &mut Map<String, Value>, k: &str, l: Vec<Value>| {
        if !l.is_empty() {
            out.insert(k.into(), Value::Array(l));
        }
    };
    put(&mut out, "g", g);
    put(&mut out, "p", p);
    if within(o.get("f"), 1_000_000.0) && o["f"].as_f64().is_some_and(|f| f > 0.0) {
        out.insert("f".into(), o["f"].clone());
    }
    put(&mut out, "fo", foes_of(o.get("fo")));
    if let Some(st) = steps_book_of(o.get("st")) {
        out.insert("st".into(), Value::Object(st));
    }
    put(&mut out, "kt", foes_of(o.get("kt")));
    if let Some(tr) = o.get("tr").filter(|t| t.is_string() && js_len(t) > 0 && js_len(t) <= ROOM_MAX) {
        out.insert("tr".into(), tr.clone());
    }
    for k in ["sb", "so", "sd"] {
        if o.get(k).and_then(Value::as_f64) == Some(1.0) {
            out.insert(k.into(), json!(1));
        }
    }
    put(&mut out, "r", r);
    let kc = kept(
        o.get("kc"),
        |e| {
            e.len() == 3
                && hex16(Some(&e[0]))
                && (e[1].as_str() == Some("*") || name_ok(Some(&e[1])))
                && within(Some(&e[2]), 1_000_000_000.0)
                && e[2].as_f64().is_some_and(|c| c > 0.0)
        },
        QUEST_ITEMS_MAX + 1,
    );
    put(&mut out, "kc", kc);
    let kq = kept(
        o.get("kq"),
        |e| {
            e.len() == 2
                && name_ok(Some(&e[0]))
                && e[1].is_object()
                && hex16(e[1].get("uid"))
                && e[1].get("questKey").is_some_and(Value::is_string)
        },
        QUEST_ITEMS_MAX,
    );
    put(&mut out, "kq", kq);
    let ks = kept(
        o.get("ks"),
        |e| {
            e.len() == 3
                && name_ok(Some(&e[0]))
                && e[1].is_object()
                && e[1].get("questKey").is_some_and(Value::is_string)
                && within(Some(&e[2]), 65_535.0)
                && e[2].as_f64().is_some_and(|n| n > 0.0)
        },
        QUEST_ITEMS_MAX,
    );
    put(&mut out, "ks", ks);
    put(&mut out, "lg", lg);
    put(&mut out, "lk", lk);
    put(&mut out, "pk", pk);
    if within(o.get("lv"), 1000.0) && o["lv"].as_f64().is_some_and(|l| l >= 1.0) {
        out.insert("lv".into(), o["lv"].clone());
    }
    if o.get("w").and_then(Value::as_f64) == Some(1.0) {
        out.insert("w".into(), json!(1));
        if name_ok(o.get("nq")) && o.get("nq").is_some() {
            out.insert("nq".into(), o["nq"].clone());
        }
    }
    Some(out)
}

fn has(t: &Map<String, Value>, k: &str) -> bool {
    t.get(k).and_then(Value::as_array).is_some_and(|a| !a.is_empty())
}
fn gold_owed(t: &Map<String, Value>) -> bool {
    list(t.get("g")).iter().any(|e| e.get(2).and_then(Value::as_f64) == Some(0.0))
}

/// `questBookOf(v)`: the book as a fresh, checked copy, or None when it holds nothing.
pub fn quest_book_of(v: Option<&Value>) -> Option<Value> {
    let o = record(v)?;
    let mut out = Map::new();
    if hex16(o.get("sd")) && o.get("sd").is_some() {
        out.insert("sd".into(), o["sd"].clone());
    }
    if count(o.get("n")) {
        out.insert("n".into(), o["n"].clone());
    }
    if o.get("ad").and_then(Value::as_f64) == Some(1.0) {
        out.insert("ad".into(), json!(1));
    }
    let all: Vec<Map<String, Value>> = list(o.get("t")).iter().filter_map(take_of).collect();
    let open_ix: Vec<usize> = (0..all.len()).filter(|&i| !all[i].contains_key("w")).collect();
    let open_ix = &open_ix[open_ix.len().saturating_sub(QUEST_TAKES_MAX)..];
    let mut won: Vec<usize> = (0..all.len())
        .filter(|&i| all[i].contains_key("w") && (has(&all[i], "p") || has(&all[i], "kq") || gold_owed(&all[i])))
        .collect();
    while won.len() > QUEST_WON_MAX {
        let gold = won.iter().position(|&i| !has(&all[i], "p") && !has(&all[i], "kq"));
        let i = gold.or_else(|| won.iter().position(|&i| !all[i].contains_key("nq")));
        won.remove(i.unwrap_or(0));
    }
    let t: Vec<Value> = (0..all.len())
        .filter(|i| open_ix.contains(i) || won.contains(i))
        .map(|i| Value::Object(all[i].clone()))
        .collect();
    if !t.is_empty() {
        out.insert("t".into(), Value::Array(t));
    }
    let dn: Vec<Value> = list(o.get("dn")).iter().filter(|k| k.is_string() && js_len(k) <= 64).cloned().collect();
    let dn = dn[dn.len().saturating_sub(QUEST_DONE_MAX)..].to_vec();
    if !dn.is_empty() {
        out.insert("dn".into(), Value::Array(dn));
    }
    let uniq = |l: Vec<&Value>, most: usize| {
        let mut seen = HashSet::new();
        let u: Vec<Value> =
            l.into_iter().filter(|x| seen.insert(x.as_str().unwrap_or("").to_string())).cloned().collect();
        u[u.len().saturating_sub(most)..].to_vec()
    };
    let nm = uniq(list(o.get("nm")).iter().filter(|s| s.is_string() && name_ok(Some(s))).collect(), QUEST_NAMED_MAX);
    if !nm.is_empty() {
        out.insert("nm".into(), Value::Array(nm));
    }
    let eg = uniq(list(o.get("eg")).iter().filter(|k| k.as_str().is_some_and(watched_ok)).collect(), QUEST_WATCHED_MAX);
    if !eg.is_empty() {
        out.insert("eg".into(), Value::Array(eg));
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

fn take_by_key<'a>(book: Option<&'a Value>, k: &KeyParts) -> Option<&'a Value> {
    list(book.and_then(|b| b.get("t")))
        .iter()
        .find(|t| t.get("s").and_then(Value::as_str) == Some(&k.s) && t.get("n").and_then(Value::as_f64) == Some(k.n))
}

/// `questStepsDone(take, sym, rooms)`: whether the server holds the steps a take asks before reward `sym`.
pub fn quest_steps_done(take: Option<&Value>, sym: &str, rooms: &[&str]) -> bool {
    let Some(take) = take.filter(|t| !t.is_null()) else { return true };
    if take.get("n").and_then(Value::as_f64) == Some(QUEST_OLD) {
        return true;
    }
    let kt: Vec<f64> = list(take.get("kt")).iter().filter_map(Value::as_f64).collect();
    let Some(st) = take.get("st").and_then(Value::as_object) else {
        let fo = list(take.get("fo"));
        return fo.is_empty() || fo.iter().any(|t| t.as_f64().is_some_and(|t| kt.contains(&t)));
    };
    let flag = |k: &str| take.get(k).and_then(Value::as_f64) == Some(1.0);
    let atom = |a: &Value| {
        let a = a.as_str().unwrap_or("");
        if let Some(n) = a.strip_prefix('k') {
            return kt.contains(&dfo_rulesc::js::string_to_number(n));
        }
        if let Some(sym) = a.strip_prefix("i:") {
            return !list(take.get("p")).iter().any(|e| e.get(0).and_then(Value::as_str) == Some(sym));
        }
        match a {
            "q" => seated_at(rooms, take.get("tr").and_then(Value::as_str)),
            "b" => flag("sb"),
            "r" => flag("so"),
            "d" => flag("sd"),
            _ => true,
        }
    };
    let steps: Option<Vec<&Value>> = if sym == "*" {
        Some(st.values().flat_map(|v| list(Some(v)).iter()).collect())
    } else {
        st.get(sym).map(|v| list(Some(v)).iter().collect())
    };
    match steps {
        None => true,
        Some(steps) => steps.iter().any(|term| list(Some(term)).iter().all(atom)),
    }
}

/// `questGoldLeft(book, key)`: what the take's item (or under `*` its begun items) may still pay.
pub fn quest_gold_left(book: Option<&Value>, key: Option<&Value>) -> f64 {
    let Some(k) = quest_key_parts(key) else { return 0.0 };
    let b = quest_book_of(book);
    let Some(take) = take_by_key(b.as_ref(), &k) else { return 0.0 };
    list(take.get("g"))
        .iter()
        .filter(|e| {
            let paid = e.get(2).and_then(Value::as_f64).unwrap_or(f64::NAN);
            if k.sym == "*" {
                paid > 0.0
            } else {
                e.get(0).and_then(Value::as_str) == Some(&k.sym)
            }
        })
        .map(|e| {
            let base = e.get(1).and_then(Value::as_f64).unwrap_or(f64::NAN);
            let paid = e.get(2).and_then(Value::as_f64).unwrap_or(f64::NAN);
            dfo_motor::jsmath::max(0.0, (base * QUEST_GOLD_FACTOR).ceil() - paid)
        })
        .fold(0.0, |s, x| s + x)
}
