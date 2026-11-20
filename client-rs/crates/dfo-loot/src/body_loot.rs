//! The wire of a peer's foe's body (`src/net/bodyLoot.js`): the digest of its takes (encode, validate, merge), a
//! record's reading, the frames' projection, the owner's verdict ledger and the constants; and what a peer's word may
//! hand another player (`src/systems/peerWord.js` neverPeerHanded, peerHanded). Pure: the block that runs it is the
//! host's.

use std::collections::VecDeque;

use dfo_items::law::ArenaData;
use dfo_items::{Item, ItemRules};
use serde_json::{json, Map, Value};

use crate::shared::js;

/// src/systems/roomLoot.js `ROOM_BASE_MAX`: the most base places a container has.
pub const ROOM_BASE_MAX: usize = 255;
/// src/systems/roomLoot.js `ROOM_CLAIMS_MAX`.
pub const ROOM_CLAIMS_MAX: usize = 32;
/// loot.js `LOOT_STACK_MAX`.
pub const LOOT_STACK_MAX: f64 = 65_535.0;
/// src/net/wire.js `FOE_SEQ_MAX`.
pub const FOE_SEQ_MAX: f64 = 1e9;
/// A grant frame's ceiling.
pub const GRANT_FRAME_MAX: usize = 12 * 1024;
/// A piece's record must fit one frame with the envelope round it.
pub const RECORD_BYTES_MAX: usize = GRANT_FRAME_MAX - 1024;
/// How near the reader stands to ask for a body's records (m).
pub const BODY_PEEK_REACH: f64 = 12.0;
/// A peek unanswered is asked again after this (ms), naming at most `PEEK_PLACES_MAX` places.
pub const PEEK_RETRY_MS: f64 = 1500.0;
pub const PEEK_PLACES_MAX: usize = 64;
/// The owner's answer budget: frames a second from one peer.
pub const BODY_ASKS_PER_S: f64 = 4.0;
/// The owner's verdict ledger: how long it keeps a verdict, and how many.
pub const VERDICT_KEEP_MS: f64 = 600_000.0;
pub const VERDICTS_MAX: usize = 256;
/// The legacy take: takes answered per peer a second, and how long one ask stands alone in flight.
pub const TAKES_PER_S: f64 = 3.0;
pub const TAKE_WINDOW_MS: f64 = 3000.0;
/// How long an owner keeps a legacy grant's pieces for the taker's "I cannot read it".
pub const GRANT_BACK_MS: f64 = 2.0 * TAKE_WINDOW_MS;
/// The hex characters of a digest's bitset.
pub const DIGEST_HEX_MAX: usize = ROOM_BASE_MAX.div_ceil(4);
/// A pool seeds its bodies' generation counter from a random base below this.
pub const GENERATION_SPACE: f64 = 1_073_741_824.0;
/// The keys of the frames this wire speaks.
pub const BODY_KEYS: [&str; 5] = ["bw", "bp", "br", "bq", "bv"];
/// The letter of credit's template (src/net/realm/realmGoldLaw.js `REALM_LETTER_TEMPLATE`).
pub const REALM_LETTER_TEMPLATE: i64 = 275;

// ---- what a peer's word may hand another player ---------------------------------------------------------------------

/// What `neverPeerHanded` reads: the template book (a row bound by nature) and the realm's lock (`isRealmLocked`).
pub struct PeerRules<'a> {
    pub rules: &'a ItemRules,
    pub realm_locked: &'a dyn Fn(&Item) -> bool,
}

/// `neverPeerHanded(item)`: a bound piece, or a letter of credit.
pub fn never_peer_handed(item: &Item, peer: &PeerRules) -> bool {
    let bound = item.get("bound") == Some(&Value::Bool(true))
        || peer.rules.book.of(item.template_index()).is_some_and(|t| t.bound == Some(true))
        || (peer.realm_locked)(item);
    bound || item.is_template(REALM_LETTER_TEMPLATE)
}

/// `peerHanded(list)`: the list without what never rides a peer's word.
pub fn peer_handed(list: Vec<Item>, peer: &PeerRules) -> Vec<Item> {
    list.into_iter().filter(|it| !never_peer_handed(it, peer)).collect()
}

// ---- the digest -----------------------------------------------------------------------------------------------------

/// A set of places as a 256-bit bitset (bit p is place p).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bits(pub [u64; 4]);

impl Bits {
    fn set(&mut self, p: usize) {
        if p < 256 {
            self.0[p / 64] |= 1 << (p % 64);
        }
    }
    /// Whether bit `p` is set.
    pub fn has(&self, p: usize) -> bool {
        p < 256 && (self.0[p / 64] >> (p % 64)) & 1 == 1
    }
    fn or(&self, o: &Bits) -> Bits {
        Bits([self.0[0] | o.0[0], self.0[1] | o.0[1], self.0[2] | o.0[2], self.0[3] | o.0[3]])
    }
    /// Lowercase hex, no leading zeros, `"0"` for none (BigInt's `toString(16)`).
    pub fn hex(&self) -> String {
        let mut s = String::new();
        for w in self.0.iter().rev() {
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
    /// From lowercase hex of at most 64 digits (`""` is none).
    pub fn from_hex(x: &str) -> Option<Bits> {
        if x.len() > 64 || !x.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return None;
        }
        let mut b = Bits::default();
        for (i, c) in x.bytes().rev().enumerate() {
            let d = u64::from(if c.is_ascii_digit() { c - b'0' } else { c - b'a' + 10 });
            b.0[i / 16] |= d << ((i % 16) * 4);
        }
        Some(b)
    }
}

/// A body's takes as a reader holds them: the generation, the places there are, the set gone and the stacks drawn
/// down (place, count; in the order first heard).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Digest {
    pub g: f64,
    pub l: f64,
    pub x: Bits,
    pub c: Vec<(i64, f64)>,
}

impl Digest {
    fn count_of(&self, p: i64) -> Option<f64> {
        self.c.iter().find(|(q, _)| *q == p).map(|(_, n)| *n)
    }
    fn put_count(&mut self, p: i64, n: f64) {
        match self.c.iter_mut().find(|(q, _)| *q == p) {
            Some(e) => e.1 = n,
            None => self.c.push((p, n)),
        }
    }
}

/// The same on the wire: `{ g, l, x, c? }`, `x` lowercase hex.
#[derive(Clone, Debug, PartialEq)]
pub struct DigestWord {
    pub g: f64,
    pub l: f64,
    pub x: String,
    pub c: Option<Vec<(i64, f64)>>,
}

impl DigestWord {
    /// The word as JSON.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("g".into(), js::number(self.g));
        m.insert("l".into(), js::number(self.l));
        m.insert("x".into(), Value::String(self.x.clone()));
        if let Some(c) = &self.c {
            m.insert("c".into(), pairs(c));
        }
        Value::Object(m)
    }
}

fn pairs(c: &[(i64, f64)]) -> Value {
    Value::Array(c.iter().map(|(p, n)| json!([p, js::number(*n)])).collect())
}

/// `hexOfPlaces(places)`: the places gone as a lowercase hex bitset (out-of-range places ignored).
pub fn hex_of_places(places: impl IntoIterator<Item = f64>) -> String {
    let mut b = Bits::default();
    for p in places {
        if p.fract() == 0.0 && p >= 0.0 && p < ROOM_BASE_MAX as f64 {
            b.set(p as usize);
        }
    }
    b.hex()
}

/// `placeGone(d, p)`.
pub fn place_gone(d: &Digest, p: usize) -> bool {
    d.x.has(p)
}

/// `digestWord(generation, length, taken, counts)`: the owner's word of a body's takes; a place gone carries no count.
pub fn digest_word(generation: f64, length: f64, taken: &[f64], counts: &[(i64, f64)]) -> DigestWord {
    let mut c: Vec<(i64, f64)> = counts.iter().copied().filter(|(p, _)| !taken.contains(&(*p as f64))).collect();
    c.sort_by_key(|(p, _)| *p);
    DigestWord { g: generation, l: length, x: hex_of_places(taken.iter().copied()), c: (!c.is_empty()).then_some(c) }
}

/// `digestEntry(i, d)`: the foes frame's entry `[i, g, l, x, c?]`.
pub fn digest_entry(i: f64, d: &DigestWord) -> Value {
    let mut a = vec![js::number(i), js::number(d.g), js::number(d.l), Value::String(d.x.clone())];
    if let Some(c) = &d.c {
        a.push(pairs(c));
    }
    Value::Array(a)
}

/// `digestKey(d)`: the word's text, the foes frame's dedupe key.
pub fn digest_key(d: &DigestWord) -> String {
    let n = js::number_to_string;
    let c = d.c.as_ref().map_or(String::new(), |c| {
        format!(".{}", c.iter().map(|(p, k)| format!("{p}:{}", n(*k))).collect::<Vec<_>>().join(","))
    });
    format!("{}.{}.{}{}", n(d.g), n(d.l), d.x, c)
}

fn int(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite() && x.fract() == 0.0)
}

/// `validDigest(w)`: a digest word off the wire, projected, or `None` (the body's digest is then ignored whole).
pub fn valid_digest(w: &Value) -> Option<Digest> {
    let o = w.as_object()?;
    let g = o.get("g").and_then(int).filter(|g| *g >= 0.0 && *g <= 9_007_199_254_740_991.0)?;
    let l = o.get("l").and_then(int).filter(|l| *l >= 0.0 && *l <= ROOM_BASE_MAX as f64)?;
    let x = o.get("x").and_then(Value::as_str)?;
    if x.len() > ((l / 4.0).ceil() as usize).max(1) {
        return None;
    }
    let bits = Bits::from_hex(x)?;
    let mut d = Digest { g, l, x: bits, c: Vec::new() };
    if let Some(c) = o.get("c") {
        let list = c.as_array().filter(|a| a.len() <= ROOM_BASE_MAX)?;
        for pair in list {
            let pr = pair.as_array().filter(|a| a.len() == 2)?;
            let p = int(&pr[0]).filter(|p| *p >= 0.0 && *p < l)?;
            let n = int(&pr[1]).filter(|n| *n >= 1.0 && *n <= LOOT_STACK_MAX)?;
            d.put_count(p as i64, n);
        }
    }
    Some(d)
}

/// `validDigestEntry(e)`: one entry of the foes frame's `bw`, `[i, g, l, x, c?]`.
pub fn valid_digest_entry(e: &Value) -> Option<(f64, Digest)> {
    let a = e.as_array().filter(|a| a.len() == 4 || a.len() == 5)?;
    let i = int(&a[0]).filter(|i| *i >= 0.0 && *i <= FOE_SEQ_MAX)?;
    let mut w = Map::new();
    w.insert("g".into(), a[1].clone());
    w.insert("l".into(), a[2].clone());
    w.insert("x".into(), a[3].clone());
    if let Some(c) = a.get(4) {
        w.insert("c".into(), c.clone());
    }
    valid_digest(&Value::Object(w)).map(|d| (i, d))
}

/// `mergeDigest(into, d)`: the larger length, the union of the places gone, the smaller count of a drawn-down stack.
/// Answers whether anything changed.
pub fn merge_digest(into: &mut Digest, d: &Digest) -> bool {
    let mut changed = false;
    if d.l > into.l {
        into.l = d.l;
        changed = true;
    }
    let x = into.x.or(&d.x);
    if x != into.x {
        into.x = x;
        changed = true;
    }
    for &(p, n) in &d.c {
        match into.count_of(p) {
            Some(was) if n >= was => {}
            _ => {
                into.put_count(p, n);
                changed = true;
            }
        }
    }
    changed
}

// ---- a record -------------------------------------------------------------------------------------------------------

/// What a reader holds at a place.
#[derive(Clone, Debug, PartialEq)]
pub enum Record {
    /// A record this build cannot read (`BAD`).
    Bad,
    /// One it must not show (`HIDDEN`).
    Hidden,
    /// The piece.
    Piece(Item),
}

/// `shareableRecord(piece)`: the piece's record as the owner offers it, or `None` when it never rides.
pub fn shareable_record(piece: &Item, peer: &PeerRules, arena: &dyn ArenaData) -> Option<Item> {
    if never_peer_handed(piece, peer) {
        return None;
    }
    let list = peer.rules.valid_loot_list(&Value::Array(vec![piece.to_value()]), arena)?;
    let [one] = <[Item; 1]>::try_from(list).ok()?;
    (js::utf16_len(&js::stringify(&one.to_value())) <= RECORD_BYTES_MAX).then_some(one)
}

/// `readRecord(rec)`: a record off a peek answer, read as this build reads a piece.
pub fn read_record(rec: &Value, peer: &PeerRules, arena: &dyn ArenaData) -> Record {
    let Some(list) = peer.rules.valid_loot_list(&Value::Array(vec![rec.clone()]), arena) else {
        return Record::Bad;
    };
    let kept = peer_handed(list, peer);
    match <[Item; 1]>::try_from(kept) {
        Ok([one]) => Record::Piece(one),
        Err(_) => Record::Hidden,
    }
}

/// What a reader makes of a body (`bodyStateOf`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyState {
    Legacy,
    Unreadable,
    Unborn,
    Born,
}

/// `bodyStateOf(digest, items)`: `items[p]` `None` where the reader has no record yet.
pub fn body_state_of(digest: Option<&Digest>, items: &[Option<Record>]) -> BodyState {
    let Some(d) = digest else { return BodyState::Legacy };
    let mut missing = false;
    for p in 0..d.l as usize {
        if place_gone(d, p) {
            continue;
        }
        match items.get(p) {
            Some(Some(Record::Bad)) => return BodyState::Unreadable,
            None | Some(None) => missing = true,
            _ => {}
        }
    }
    if missing {
        BodyState::Unborn
    } else {
        BodyState::Born
    }
}

/// `placesLacking(digest, items, max)`: the places still without a record (not gone), at most `max`, in order.
pub fn places_lacking(d: &Digest, items: &[Option<Record>], max: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for p in 0..d.l as usize {
        if out.len() >= max {
            break;
        }
        if !place_gone(d, p) && items.get(p).is_none_or(Option::is_none) {
            out.push(p);
        }
    }
    out
}

// ---- the frames -----------------------------------------------------------------------------------------------------

fn place(v: &Value) -> Option<usize> {
    int(v).filter(|p| *p >= 0.0 && *p < ROOM_BASE_MAX as f64).map(|p| p as usize)
}

/// `validPeek(bp)`: the places, each once, at most `PEEK_PLACES_MAX` read.
pub fn valid_peek(bp: &Value) -> Option<Vec<usize>> {
    let a = bp.as_array()?;
    let mut out = Vec::new();
    for p in a.iter().take(PEEK_PLACES_MAX).filter_map(place) {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    Some(out)
}

/// src/systems/roomLoot.js `validRoomId(id)`: 3 to 80 of `[A-Za-z0-9_.:-]`.
pub fn valid_room_id(id: &Value) -> bool {
    id.as_str().is_some_and(|s| {
        (3..=80).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.:-".contains(&b))
    })
}

/// src/systems/roomLoot.js `claimOf(id, from)`: whether peer `from` made claim `id`.
pub fn claim_of(id: &str, from: &str) -> bool {
    id.starts_with(&format!("{from}:"))
}

/// A claim off the wire: `{ id, p, n }`.
#[derive(Clone, Debug, PartialEq)]
pub struct WireClaim {
    pub id: String,
    pub p: usize,
    pub n: f64,
}

/// `validClaims(bq, from)`: the claims of a frame sent by `from`, each id once, at most `ROOM_CLAIMS_MAX` read.
pub fn valid_claims(bq: &Value, from: &str) -> Option<Vec<WireClaim>> {
    let a = bq.as_array()?;
    let mut out: Vec<WireClaim> = Vec::new();
    for c in a.iter().take(ROOM_CLAIMS_MAX) {
        let Some(o) = c.as_object() else { continue };
        let Some(id) = o.get("id").filter(|v| valid_room_id(v)).and_then(Value::as_str) else { continue };
        if !claim_of(id, from) {
            continue;
        }
        let Some(p) = o.get("p").and_then(place) else { continue };
        let Some(n) = o.get("n").and_then(int).filter(|n| *n >= 1.0 && *n <= LOOT_STACK_MAX) else { continue };
        if out.iter().any(|w| w.id == id) {
            continue;
        }
        out.push(WireClaim { id: id.to_string(), p, n });
    }
    Some(out)
}

/// A verdict off the wire: `[id, granted]` or `[id, 0, 1]` withdrawn.
#[derive(Clone, Debug, PartialEq)]
pub struct WireVerdict {
    pub id: String,
    pub g: f64,
    pub withdrawn: bool,
}

/// `validVerdicts(bv)`.
pub fn valid_verdicts(bv: &Value) -> Option<Vec<WireVerdict>> {
    let a = bv.as_array()?;
    let mut out = Vec::new();
    for v in a.iter().take(ROOM_CLAIMS_MAX * 2) {
        let Some(e) = v.as_array().filter(|e| e.len() == 2 || e.len() == 3) else { continue };
        if !valid_room_id(&e[0]) {
            continue;
        }
        let Some(g) = int(&e[1]).filter(|g| *g >= 0.0 && *g <= LOOT_STACK_MAX) else { continue };
        let withdrawn = e.get(2).and_then(Value::as_f64) == Some(1.0);
        out.push(WireVerdict { id: e[0].as_str().unwrap_or_default().to_string(), g, withdrawn });
    }
    Some(out)
}

/// `validRecords(br)`: `[place, record]` pairs, at most `PEEK_PLACES_MAX` read, the record an object or array.
pub fn valid_records(br: &Value) -> Option<Vec<(usize, Value)>> {
    let a = br.as_array()?;
    let mut out = Vec::new();
    for e in a.iter().take(PEEK_PLACES_MAX) {
        let Some(e) = e.as_array().filter(|e| e.len() == 2) else { continue };
        let Some(p) = place(&e[0]) else { continue };
        if e[1].is_object() || e[1].is_array() {
            out.push((p, e[1].clone()));
        }
    }
    Some(out)
}

/// `pageOfRecords(places, records, room)`: as many of the asked places' records as fit one frame, in order.
pub fn page_of_records(places: &[usize], records: &[Option<Value>], room: usize) -> Vec<(usize, Value)> {
    let mut out = Vec::new();
    let mut bytes = 2;
    for &p in places {
        let Some(Some(rec)) = records.get(p) else { continue };
        let n = js::utf16_len(&js::stringify(rec)) + p.to_string().len() + 4;
        if !out.is_empty() && bytes + n > room {
            break;
        }
        out.push((p, rec.clone()));
        bytes += n;
    }
    out
}

fn k_value(k: Option<&str>) -> Value {
    k.map_or(Value::Null, |k| Value::String(k.into()))
}

/// `peekFrame(to, k, i, places)`.
pub fn peek_frame(to: &str, k: Option<&str>, i: f64, places: &[usize]) -> Value {
    json!({ "to": to, "k": k_value(k), "i": js::number(i), "bp": places })
}

/// `claimsFrame(to, k, i, g, claims)`.
pub fn claims_frame(to: &str, k: Option<&str>, i: f64, g: f64, claims: &[WireClaim]) -> Value {
    let bq: Vec<Value> = claims.iter().map(|c| json!({ "id": c.id, "p": c.p, "n": js::number(c.n) })).collect();
    json!({ "to": to, "k": k_value(k), "i": js::number(i), "g": js::number(g), "bq": bq })
}

/// `answerFrame(to, k, i, digest, records)`.
pub fn answer_frame(to: &str, k: Option<&str>, i: f64, digest: &DigestWord, records: &[(usize, Value)]) -> Value {
    let br: Vec<Value> = records.iter().map(|(p, r)| json!([p, r])).collect();
    json!({ "to": to, "k": k_value(k), "i": js::number(i), "bw": digest.to_value(), "br": br })
}

/// `verdictFrame(to, k, i, digest, verdicts)`.
pub fn verdict_frame(
    to: &str,
    k: Option<&str>,
    i: f64,
    digest: Option<&DigestWord>,
    verdicts: &[(String, f64)],
) -> Value {
    let mut m = Map::new();
    m.insert("to".into(), Value::String(to.into()));
    m.insert("k".into(), k_value(k));
    m.insert("i".into(), js::number(i));
    if let Some(d) = digest {
        m.insert("bw".into(), d.to_value());
    }
    m.insert("bv".into(), Value::Array(verdicts.iter().map(|(id, g)| json!([id, js::number(*g)])).collect()));
    Value::Object(m)
}

// ---- the owner's verdict ledger -------------------------------------------------------------------------------------

/// One verdict the owner judged.
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub to: String,
    pub i: f64,
    pub bg: f64,
    pub p: f64,
    pub g: f64,
    pub at: f64,
    /// Verdict frames for the claim still waiting in the owner's hit queue.
    pub in_flight: f64,
    pub flight_at: f64,
}

/// `makeVerdictLedger({ keepMs, max })`: a claim id to its verdict, kept `keep_ms`, at most `max` (the oldest go).
#[derive(Clone, Debug)]
pub struct VerdictLedger {
    keep_ms: f64,
    max: usize,
    by_id: VecDeque<(String, Verdict)>,
}

impl Default for VerdictLedger {
    fn default() -> Self {
        VerdictLedger::new(VERDICT_KEEP_MS, VERDICTS_MAX)
    }
}

impl VerdictLedger {
    pub fn new(keep_ms: f64, max: usize) -> Self {
        VerdictLedger { keep_ms, max, by_id: VecDeque::new() }
    }
    /// The entry for `id` unless it has aged out (an aged one is dropped).
    pub fn get(&mut self, id: &str, now: f64) -> Option<&mut Verdict> {
        let at = self.by_id.iter().position(|(k, _)| k == id)?;
        if now - self.by_id[at].1.at > self.keep_ms {
            self.by_id.remove(at);
            return None;
        }
        Some(&mut self.by_id[at].1)
    }
    /// Records a verdict (its `to`, `i`, `bg`, `p` and `g`) at `now`, the newest, nothing in flight.
    pub fn set(&mut self, id: &str, v: Verdict, now: f64) -> &mut Verdict {
        self.by_id.retain(|(k, _)| k != id);
        let v = Verdict { at: now, in_flight: 0.0, flight_at: 0.0, ..v };
        self.by_id.push_back((id.into(), v));
        while self.by_id.len() > self.max {
            self.by_id.pop_front();
        }
        let last = self.by_id.len() - 1;
        &mut self.by_id[last].1
    }
    pub fn clear(&mut self) {
        self.by_id.clear();
    }
    pub fn size(&self) -> usize {
        self.by_id.len()
    }
}
