//! src/net/bodyLoot.js: a body's takes as a digest, the body frames' projections and the owner's verdict ledger.
//! shareableRecord and readRecord (the item law, loot.js validLootList and src/systems/peerWord.js) are not here: a reader's
//! records come in as `ItemSlot`s.

use serde_json::{json, Map, Value};

use super::util::{js_json, js_num_str};
use crate::js::{is_integer, is_safe_integer};

/// src/net/bodyLoot.js `GRANT_FRAME_MAX`: the largest frame a grant rides.
pub const GRANT_FRAME_MAX: usize = 12 * 1024;
/// src/net/bodyLoot.js `RECORD_BYTES_MAX`: the largest record a place offers.
pub const RECORD_BYTES_MAX: usize = GRANT_FRAME_MAX - 1024;
/// src/net/bodyLoot.js `BODY_PEEK_REACH`.
pub const BODY_PEEK_REACH: f64 = 12.0;
/// src/net/bodyLoot.js `PEEK_RETRY_MS`.
pub const PEEK_RETRY_MS: f64 = 1500.0;
/// src/net/bodyLoot.js `PEEK_PLACES_MAX`: the most places a peek asks.
pub const PEEK_PLACES_MAX: usize = 64;
/// src/net/bodyLoot.js `BODY_ASKS_PER_S`.
pub const BODY_ASKS_PER_S: f64 = 4.0;
/// src/net/bodyLoot.js `VERDICT_KEEP_MS`: how long a verdict is kept.
pub const VERDICT_KEEP_MS: f64 = 600_000.0;
/// src/net/bodyLoot.js `VERDICTS_MAX`: the most verdicts kept.
pub const VERDICTS_MAX: usize = 256;
/// src/net/bodyLoot.js `TAKES_PER_S`.
pub const TAKES_PER_S: f64 = 3.0;
/// src/net/bodyLoot.js `TAKE_WINDOW_MS`.
pub const TAKE_WINDOW_MS: f64 = 3000.0;
/// src/net/bodyLoot.js `GRANT_BACK_MS`.
pub const GRANT_BACK_MS: f64 = 2.0 * TAKE_WINDOW_MS;
/// src/systems/roomLoot.js `ROOM_BASE_MAX`: the most places a body has.
pub const ROOM_BASE_MAX: usize = 255;
/// src/systems/roomLoot.js `ROOM_CLAIMS_MAX`: the most claims a frame carries.
pub const ROOM_CLAIMS_MAX: usize = 32;
/// loot.js `LOOT_STACK_MAX`.
pub const LOOT_STACK_MAX: f64 = 65535.0;
/// src/net/wire.js `FOE_SEQ_MAX`.
pub const FOE_SEQ_MAX: f64 = 1e9;
/// src/net/bodyLoot.js `DIGEST_HEX_MAX`.
pub const DIGEST_HEX_MAX: usize = ROOM_BASE_MAX.div_ceil(4);
/// src/net/bodyLoot.js `GENERATION_SPACE`.
pub const GENERATION_SPACE: f64 = 1_073_741_824.0;
/// src/net/bodyLoot.js `BODY_KEYS`: the keys of the frames this file speaks.
pub const BODY_KEYS: [&str; 5] = ["bw", "bp", "br", "bq", "bv"];

/// The places gone, bit p place p (the JS BigInt; 256 bits hold any 64-hex digest).
pub type Bits = [u64; 4];

fn int_of(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| is_integer(*x))
}

fn place_ok(v: Option<&Value>) -> Option<usize> {
    int_of(v).filter(|p| (0.0..ROOM_BASE_MAX as f64).contains(p)).map(|p| p as usize)
}

/// BigInt `toString(16)`: lowercase, no leading zeros, "0" for none.
pub fn bits_hex(x: &Bits) -> String {
    let mut s = String::new();
    for w in x.iter().rev() {
        if s.is_empty() {
            if *w != 0 {
                s = format!("{w:x}");
            }
        } else {
            s.push_str(&format!("{w:016x}"));
        }
    }
    if s.is_empty() {
        "0".into()
    } else {
        s
    }
}

/// src/net/bodyLoot.js `hexOfPlaces`: a set of places gone as lowercase hex (whole numbers under ROOM_BASE_MAX; others dropped).
pub fn hex_of_places(places: &[f64]) -> String {
    let mut x: Bits = [0; 4];
    for &p in places {
        if is_integer(p) && (0.0..ROOM_BASE_MAX as f64).contains(&p) {
            let p = p as usize;
            x[p / 64] |= 1 << (p % 64);
        }
    }
    bits_hex(&x)
}

/// A body's takes as a reader holds them (src/net/bodyLoot.js `Digest`).
#[derive(Clone, Debug, PartialEq)]
pub struct Digest {
    /// The body's generation.
    pub g: f64,
    /// The places there are.
    pub l: f64,
    /// The places gone.
    pub x: Bits,
    /// The stacks drawn down, place to count, in the order first set.
    pub c: Vec<(usize, f64)>,
}

impl Digest {
    /// The digest as the fixtures write it: `x` as hex, `c` as pairs.
    pub fn to_value(&self) -> Value {
        let c: Vec<Value> = self.c.iter().map(|(p, n)| json!([p, n])).collect();
        json!({"g": self.g, "l": self.l, "x": bits_hex(&self.x), "c": c})
    }
}

/// src/net/bodyLoot.js `placeGone`: whether place `p` is gone.
pub fn place_gone(d: &Digest, p: f64) -> bool {
    // a shift past the set (or a negative one, a left shift) reads a clear bit
    if !is_integer(p) || !(0.0..256.0).contains(&p) {
        return false;
    }
    let p = p as usize;
    (d.x[p / 64] >> (p % 64)) & 1 == 1
}

/// src/net/bodyLoot.js `digestWord`: the owner's word of a body's takes - `{ g, l, x, c? }`.
pub fn digest_word(generation: f64, length: f64, taken: &[f64], counts: &[(f64, f64)]) -> Value {
    let mut c: Vec<(f64, f64)> = counts.iter().copied().filter(|(p, _)| !taken.contains(p)).collect();
    // a stable insertion sort: `a[0] - b[0]`, NaN as equal, never a panic
    for i in 1..c.len() {
        let mut j = i;
        while j > 0 && c[j - 1].0 - c[j].0 > 0.0 {
            c.swap(j - 1, j);
            j -= 1;
        }
    }
    let mut m = Map::new();
    m.insert("g".into(), json!(generation));
    m.insert("l".into(), json!(length));
    m.insert("x".into(), json!(hex_of_places(taken)));
    if !c.is_empty() {
        m.insert("c".into(), json!(c.iter().map(|(p, n)| json!([p, n])).collect::<Vec<_>>()));
    }
    Value::Object(m)
}

/// src/net/bodyLoot.js `digestEntry`: a digest word as the foes frame's entry, `[i, g, l, x, c?]`.
pub fn digest_entry(i: f64, d: &Value) -> Value {
    let mut e = vec![json!(i), d["g"].clone(), d["l"].clone(), d["x"].clone()];
    if let Some(c) = d.get("c").filter(|c| !c.is_null()) {
        e.push(c.clone());
    }
    Value::Array(e)
}

/// src/net/bodyLoot.js `digestKey`: a digest word's text, for the foes frame's dedupe key.
pub fn digest_key(d: &Value) -> String {
    let n = |v: &Value| v.as_f64().map_or_else(|| v.as_str().unwrap_or("").to_string(), js_num_str);
    let mut s = format!("{}.{}.{}", n(&d["g"]), n(&d["l"]), n(&d["x"]));
    if let Some(c) = d.get("c").and_then(Value::as_array) {
        let pairs: Vec<String> = c.iter().map(|pn| format!("{}:{}", n(&pn[0]), n(&pn[1]))).collect();
        s.push('.');
        s.push_str(&pairs.join(","));
    }
    s
}

/// src/net/bodyLoot.js `validDigest`: a digest word off the wire, projected, or None - never half landed.
pub fn valid_digest(w: &Value) -> Option<Digest> {
    let m = w.as_object()?;
    let g = m.get("g").and_then(Value::as_f64).filter(|g| is_safe_integer(*g) && *g >= 0.0)?;
    let l = int_of(m.get("l")).filter(|l| (0.0..=ROOM_BASE_MAX as f64).contains(l))?;
    let x = m.get("x").and_then(Value::as_str)?;
    let hex_ok = x.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !hex_ok || x.len() > ((l / 4.0).ceil() as usize).max(1) {
        return None;
    }
    let mut bits: Bits = [0; 4];
    for (k, ch) in x.bytes().rev().enumerate() {
        let d = u64::from((ch as char).to_digit(16)?);
        bits[k / 16] |= d << ((k % 16) * 4);
    }
    let mut counts: Vec<(usize, f64)> = Vec::new();
    if let Some(c) = m.get("c") {
        let c = c.as_array().filter(|c| c.len() <= ROOM_BASE_MAX)?;
        for pair in c {
            let pair = pair.as_array().filter(|p| p.len() == 2)?;
            let p = int_of(pair.first()).filter(|p| *p >= 0.0 && *p < l)? as usize;
            let n = int_of(pair.get(1)).filter(|n| (1.0..=LOOT_STACK_MAX).contains(n))?;
            match counts.iter_mut().find(|(q, _)| *q == p) {
                Some(e) => e.1 = n,
                None => counts.push((p, n)),
            }
        }
    }
    Some(Digest { g, l, x: bits, c: counts })
}

/// src/net/bodyLoot.js `validDigestEntry`: one entry of the foes frame's `bw`, `[i, g, l, x, c?]`, as `(i, digest)`.
pub fn valid_digest_entry(e: &Value) -> Option<(f64, Digest)> {
    let a = e.as_array().filter(|a| a.len() == 4 || a.len() == 5)?;
    let i = int_of(a.first()).filter(|i| (0.0..=FOE_SEQ_MAX).contains(i))?;
    let mut w = Map::new();
    for (k, v) in ["g", "l", "x"].iter().zip(&a[1..4]) {
        w.insert((*k).into(), v.clone());
    }
    if let Some(c) = a.get(4) {
        w.insert("c".into(), c.clone());
    }
    Some((i, valid_digest(&Value::Object(w))?))
}

/// src/net/bodyLoot.js `mergeDigest`: the monotone merge into what a reader holds of this generation; whether it changed.
pub fn merge_digest(into: &mut Digest, d: &Digest) -> bool {
    let mut changed = false;
    if d.l > into.l {
        into.l = d.l;
        changed = true;
    }
    for k in 0..4 {
        let x = into.x[k] | d.x[k];
        if x != into.x[k] {
            into.x[k] = x;
            changed = true;
        }
    }
    for &(p, n) in &d.c {
        match into.c.iter_mut().find(|(q, _)| *q == p) {
            Some(e) if n < e.1 => {
                e.1 = n;
                changed = true;
            }
            Some(_) => {}
            None => {
                into.c.push((p, n));
                changed = true;
            }
        }
    }
    changed
}

/// What a reader holds of one place (src/net/bodyLoot.js's item slot: undefined, BAD, HIDDEN or a piece).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemSlot {
    /// No record yet.
    Missing,
    /// A record this build cannot read.
    Bad,
    /// A record this reader must not be shown.
    Hidden,
    /// A piece.
    Piece,
}

fn slot(items: &[ItemSlot], p: usize) -> ItemSlot {
    items.get(p).copied().unwrap_or(ItemSlot::Missing)
}

/// src/net/bodyLoot.js `bodyStateOf`: 'legacy', 'unreadable', 'unborn' or 'born'.
pub fn body_state_of(digest: Option<&Digest>, items: &[ItemSlot]) -> &'static str {
    let Some(d) = digest else { return "legacy" };
    let mut missing = false;
    for p in 0..d.l as usize {
        if place_gone(d, p as f64) {
            continue;
        }
        match slot(items, p) {
            ItemSlot::Bad => return "unreadable",
            ItemSlot::Missing => missing = true,
            _ => {}
        }
    }
    if missing {
        "unborn"
    } else {
        "born"
    }
}

/// src/net/bodyLoot.js `placesLacking`: the places a reader still lacks a record for, at most `max`, in order.
pub fn places_lacking(d: &Digest, items: &[ItemSlot], max: usize) -> Vec<usize> {
    (0..d.l as usize).filter(|&p| !place_gone(d, p as f64) && slot(items, p) == ItemSlot::Missing).take(max).collect()
}

/// src/net/bodyLoot.js `validPeek`: a peek's places, each once, at most PEEK_PLACES_MAX; None when `bp` is no list.
pub fn valid_peek(bp: &Value) -> Option<Vec<usize>> {
    let a = bp.as_array()?;
    let mut out: Vec<usize> = Vec::new();
    for p in a.iter().take(PEEK_PLACES_MAX) {
        if let Some(p) = place_ok(Some(p)) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    Some(out)
}

/// src/systems/roomLoot.js `validRoomId`: a claim's id.
pub fn valid_room_id(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str).is_some_and(|s| {
        (3..=80).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.:-".contains(&b))
    })
}

/// A claim off the wire (src/net/bodyLoot.js `validClaims`'s entry).
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    /// The claim's id, naming its claimer.
    pub id: String,
    /// The place.
    pub p: usize,
    /// The count.
    pub n: f64,
}

/// src/net/bodyLoot.js `validClaims`: the claims of a frame sent by `from`, each id once; None when `bq` is no list.
pub fn valid_claims(bq: &Value, from: &str) -> Option<Vec<Claim>> {
    let a = bq.as_array()?;
    let mut out: Vec<Claim> = Vec::new();
    for c in a.iter().take(ROOM_CLAIMS_MAX) {
        if !c.is_object() || !valid_room_id(c.get("id")) {
            continue;
        }
        let id = c["id"].as_str().unwrap_or("");
        // src/systems/roomLoot.js claimOf: the id names its claimer
        if !id.starts_with(&format!("{from}:")) {
            continue;
        }
        let (Some(p), Some(n)) =
            (place_ok(c.get("p")), int_of(c.get("n")).filter(|n| (1.0..=LOOT_STACK_MAX).contains(n)))
        else {
            continue;
        };
        if out.iter().any(|o| o.id == id) {
            continue;
        }
        out.push(Claim { id: id.to_string(), p, n });
    }
    Some(out)
}

/// src/net/bodyLoot.js `validVerdicts`: `(id, granted, withdrawn)`; None when `bv` is no list.
pub fn valid_verdicts(bv: &Value) -> Option<Vec<(String, f64, bool)>> {
    let a = bv.as_array()?;
    let mut out = Vec::new();
    for v in a.iter().take(ROOM_CLAIMS_MAX * 2) {
        let Some(v) = v.as_array().filter(|v| v.len() == 2 || v.len() == 3) else { continue };
        if !valid_room_id(v.first()) {
            continue;
        }
        let Some(g) = int_of(v.get(1)).filter(|g| (0.0..=LOOT_STACK_MAX).contains(g)) else { continue };
        out.push((v[0].as_str().unwrap_or("").to_string(), g, v.get(2).and_then(Value::as_f64) == Some(1.0)));
    }
    Some(out)
}

/// src/net/bodyLoot.js `validRecords`: a peek answer's `[place, record]` pairs; None when `br` is no list.
pub fn valid_records(br: &Value) -> Option<Vec<(usize, Value)>> {
    let a = br.as_array()?;
    let out = a
        .iter()
        .take(PEEK_PLACES_MAX)
        .filter_map(|e| {
            let e = e.as_array().filter(|e| e.len() == 2)?;
            let p = place_ok(e.first())?;
            matches!(e[1], Value::Object(_) | Value::Array(_)).then(|| (p, e[1].clone()))
        })
        .collect();
    Some(out)
}

/// src/net/bodyLoot.js `pageOfRecords`: as many of the asked places' records as fit one frame of `room`, in the asked order.
pub fn page_of_records(places: &[usize], records: &[Value], room: usize) -> Vec<(usize, Value)> {
    let mut out: Vec<(usize, Value)> = Vec::new();
    let mut bytes = 2;
    for &p in places {
        let Some(rec) = records.get(p).filter(|r| crate::peer::util::truthy(Some(r))) else { continue };
        let n = js_json(rec).encode_utf16().count() + p.to_string().len() + 4;
        if !out.is_empty() && bytes + n > room {
            break;
        }
        out.push((p, rec.clone()));
        bytes += n;
    }
    out
}

/// One verdict the owner judged (src/net/bodyLoot.js `makeVerdictLedger`'s entry).
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    /// The claimer.
    pub to: String,
    /// The body.
    pub i: f64,
    /// The body's generation.
    pub bg: f64,
    /// The place.
    pub p: f64,
    /// The count granted.
    pub g: f64,
    /// When it was judged.
    pub at: f64,
    /// Verdict frames for it still in the hit queue.
    pub in_flight: u32,
    /// When the last of them was queued.
    pub flight_at: f64,
}

/// src/net/bodyLoot.js `makeVerdictLedger`: a claim id to what the owner judged, kept `keep_ms`, at most `max`.
#[derive(Clone, Debug)]
pub struct VerdictLedger {
    keep_ms: f64,
    max: usize,
    by_id: Vec<(String, Verdict)>,
}

impl Default for VerdictLedger {
    fn default() -> Self {
        Self::new(VERDICT_KEEP_MS, VERDICTS_MAX)
    }
}

impl VerdictLedger {
    /// An empty ledger.
    pub fn new(keep_ms: f64, max: usize) -> Self {
        Self { keep_ms, max, by_id: Vec::new() }
    }

    /// `get`: the entry for `id` unless it has aged out.
    pub fn get(&mut self, id: &str, now: f64) -> Option<&mut Verdict> {
        let i = self.by_id.iter().position(|(k, _)| k == id)?;
        if now - self.by_id[i].1.at > self.keep_ms {
            self.by_id.remove(i);
            return None;
        }
        Some(&mut self.by_id[i].1)
    }

    /// `set`: judge `id` anew (to, i, bg, p, g), the newest last; the oldest go past `max`. Read it back with `get`.
    pub fn set(&mut self, id: &str, (to, i, bg, p, g): (&str, f64, f64, f64, f64), now: f64) {
        self.by_id.retain(|(k, _)| k != id);
        let v = Verdict { to: to.to_string(), i, bg, p, g, at: now, in_flight: 0, flight_at: 0.0 };
        self.by_id.push((id.to_string(), v));
        let over = self.by_id.len().saturating_sub(self.max);
        self.by_id.drain(..over);
    }

    /// The ids kept, oldest first.
    pub fn ids(&self) -> Vec<&str> {
        self.by_id.iter().map(|(k, _)| k.as_str()).collect()
    }

    /// `clear`.
    pub fn clear(&mut self) {
        self.by_id.clear();
    }

    /// `size`.
    pub fn size(&self) -> usize {
        self.by_id.len()
    }
}
