//! The room's claim law for one shared container (`src/systems/roomLoot.js`): its state as the room's word builds it
//! (`roomState`, `carriedBase`), the merge of a word into it (`mergeRoomWord`), the seat's verdict on a claim or a put
//! (`judgeRoomClaim`, `answerRoomClaim`, `roomClaimOrder`), the list a client holds for it (`composeRoomView`) and the
//! words the seat and a claimer say (`roomWord`, `claimWord`, `recentAnswers`).
//!
//! dfo-rulese's `scenes::room_loot` holds the dice, the terms' order and the base's signature; dfo-wire's `gs::room`
//! the word's projection (`validRoomWord`). This module ports the half both left: the cupboards of a building
//! (src/world/interior/interiorRoomLoot.js) and a dungeon's piles and bodies (src/scenes/roomLootHost.js) run their
//! claims through it.
//!
//! CLIENT-DECIDES: src/systems/roomLoot.js:468 `judgeRoomClaim`: the room's seat (a client) grants every take and put.
//! Server: judge the claims itself, or have the relay check the verdicts.

use serde_json::{json, Map, Value};

use dfo_rulese::scenes::room_loot::{base_signature, room_terms_beat, same_room_terms, RoomTerms};

/// src/systems/roomLoot.js `ROOM_CLAIMS_MAX`: the most claims (and the most puts) one word carries.
pub const ROOM_CLAIMS_MAX: usize = 32;
/// src/systems/roomLoot.js `ROOM_ANSWERS_KEPT`: the verdicts a seat's word carries; a state remembers four times as many.
pub const ROOM_ANSWERS_KEPT: usize = 32;
/// src/systems/loot/loot.js `LOOT_LIST_MAX`: the most stored pieces a container holds.
pub const LOOT_LIST_MAX: usize = 64;

/// A carried base (`carriedBase`): the live pieces by place, their counts as minted, their signature and the records
/// as the word said them.
#[derive(Clone, Debug, PartialEq)]
pub struct CarriedBase {
    pub items: Vec<Value>,
    pub full: Vec<Option<f64>>,
    pub h: String,
    pub records: Vec<Value>,
}

/// One container's state as this client knows the room's word (`roomState`). The maps keep the JS insertion order.
#[derive(Clone, Debug, PartialEq)]
pub struct RoomState {
    pub terms: RoomTerms,
    /// The base places gone.
    pub taken: Vec<f64>,
    /// A drawn-down base stack's count, by place.
    pub counts: Vec<(f64, f64)>,
    pub stored: Vec<Value>,
    pub ids: Vec<String>,
    /// The verdicts heard: claim id -> count granted.
    pub answers: Vec<(String, f64)>,
    /// The claims and puts heard that no verdict has answered.
    pub claims: Vec<(String, Value)>,
    pub base: Option<CarriedBase>,
}

/// What `mergeRoomWord` answers besides the state.
#[derive(Clone, Debug, PartialEq)]
pub struct Merged {
    pub changed: bool,
    pub answered: Vec<(String, f64)>,
}

/// Where a piece of a composed list stands: a base place or a stored piece's id, and its count.
#[derive(Clone, Debug, PartialEq)]
pub enum Seen {
    Place { p: f64, n: f64 },
    Stored { sp: String, n: f64 },
}

/// A player's claims in flight and puts not yet landed (`composeRoomView`'s `pending`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pending {
    pub places: Vec<(f64, f64)>,
    pub stored: Vec<(String, f64)>,
    /// `{ it, id }`.
    pub puts: Vec<(Value, String)>,
}

fn is_int(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0
}

/// `pieceCount(it)`: a piece's stack, or one.
pub fn piece_count(it: &Value) -> f64 {
    match it.get("stackCount").and_then(Value::as_f64) {
        Some(n) if is_int(n) && n > 0.0 => n,
        _ => 1.0,
    }
}

fn get_num(v: &[(f64, f64)], k: f64) -> Option<f64> {
    v.iter().find(|(i, _)| *i == k).map(|(_, n)| *n)
}
fn set_num(v: &mut Vec<(f64, f64)>, k: f64, n: f64) {
    match v.iter_mut().find(|(i, _)| *i == k) {
        Some(e) => e.1 = n,
        None => v.push((k, n)),
    }
}

impl RoomState {
    /// `roomState(terms)`: a fresh state.
    pub fn new(terms: RoomTerms) -> Self {
        RoomState {
            terms,
            taken: vec![],
            counts: vec![],
            stored: vec![],
            ids: vec![],
            answers: vec![],
            claims: vec![],
            base: None,
        }
    }

    fn answer(&self, id: &str) -> Option<f64> {
        self.answers.iter().find(|(i, _)| i == id).map(|(_, g)| *g)
    }

    /// `answerRoomClaim(state, id, g)`: the claim answered, the oldest verdicts let go past four words' worth.
    pub fn answer_claim(&mut self, id: &str, g: f64) {
        match self.answers.iter_mut().find(|(i, _)| i == id) {
            Some(e) => e.1 = g,
            None => self.answers.push((id.to_string(), g)),
        }
        self.claims.retain(|(i, _)| i != id);
        while self.answers.len() > ROOM_ANSWERS_KEPT * 4 {
            self.answers.remove(0);
        }
    }

    /// `hearRoomClaim(state, cl)`: a claim kept for a verdict, the oldest let go past two words' worth.
    fn hear_claim(&mut self, cl: Value) {
        let id = id_of(&cl);
        if self.answer(&id).is_some() || self.claims.iter().any(|(i, _)| *i == id) {
            return;
        }
        self.claims.push((id, cl));
        while self.claims.len() > ROOM_CLAIMS_MAX * 2 {
            self.claims.remove(0);
        }
    }

    /// `recentAnswers(state)`: the latest verdicts a seat's word carries.
    pub fn recent_answers(&self) -> Vec<(String, f64)> {
        let from = self.answers.len().saturating_sub(ROOM_ANSWERS_KEPT);
        self.answers[from..].to_vec()
    }
}

/// A claim's id as a Map key reads it (`String(id)` for a string; the JS keys by value, and ids are strings).
fn id_of(cl: &Value) -> String {
    match cl.get("id") {
        Some(Value::String(s)) => s.clone(),
        Some(v) => v.to_string(),
        None => "undefined".into(),
    }
}

/// `carriedBase(records)`: a carried base off a word's records.
pub fn carried_base(records: &[Value]) -> CarriedBase {
    let items: Vec<Value> = records.to_vec();
    let full = items.iter().map(|it| it.get("stackCount").and_then(Value::as_f64).filter(|n| is_int(*n))).collect();
    CarriedBase { h: base_signature(&items), full, items, records: records.to_vec() }
}

fn word_terms(w: &Value) -> RoomTerms {
    RoomTerms {
        g: w["g"].as_f64().unwrap_or(0.0),
        lv: w["lv"].as_f64().unwrap_or(0.0),
        n: w.get("n").and_then(Value::as_f64),
        tm: w.get("tm").and_then(Value::as_f64).unwrap_or(0.0),
        h: w.get("h").and_then(Value::as_str).map(String::from),
    }
}

fn list<'a>(w: &'a Value, k: &str) -> &'a [Value] {
    w.get(k).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn with_stale(cl: &Value) -> Value {
    let mut c = cl.clone();
    if let Some(o) = c.as_object_mut() {
        o.insert("stale".into(), Value::Bool(true));
    }
    c
}

/// `mergeRoomWord(state, w)`: a projected word (dfo-wire's `validRoomWord`) into a state, or a fresh state when the
/// word names a base whose terms beat it. A word for a losing base is dropped, its claims heard as stale.
pub fn merge_room_word(state: Option<RoomState>, w: &Value) -> (Option<RoomState>, Merged) {
    let wt = word_terms(w);
    let carried = state.as_ref().is_some_and(|s| s.terms.h.is_some());
    let has_b = w.get("b").is_some_and(|b| !b.is_null());
    let mut changed = false;
    let mut st = match state {
        Some(mut st) if same_room_terms(Some(&wt), Some(&st.terms)) && (!carried || wt.h == st.terms.h) => {
            if wt.tm < st.terms.tm {
                st.terms.tm = wt.tm;
            }
            st
        }
        st if st.as_ref().is_none_or(|s| room_terms_beat(&wt, Some(&s.terms)) && (!carried || has_b)) => {
            let mut fresh = RoomState::new(RoomTerms {
                g: wt.g,
                lv: wt.lv,
                n: Some(wt.n.unwrap_or(1.0)),
                tm: wt.tm,
                h: if has_b { wt.h.clone() } else { None },
            });
            if has_b {
                fresh.base = Some(carried_base(list(w, "b")));
            }
            changed = true;
            fresh
        }
        Some(mut st) => {
            for cl in list(w, "q").iter().chain(list(w, "a")) {
                st.hear_claim(with_stale(cl));
            }
            return (Some(st), Merged { changed: false, answered: vec![] });
        }
        None => unreachable!("a missing state is always replaced"),
    };
    for i in list(w, "x").iter().filter_map(Value::as_f64) {
        if !st.taken.contains(&i) {
            st.taken.push(i);
            changed = true;
        }
    }
    for pair in list(w, "c") {
        let (i, n) = (pair[0].as_f64().unwrap_or(f64::NAN), pair[1].as_f64().unwrap_or(f64::NAN));
        if get_num(&st.counts, i).is_none_or(|was| n < was) {
            set_num(&mut st.counts, i, n);
            changed = true;
        }
    }
    if let Some(s) = w.get("s").and_then(Value::as_array) {
        st.stored = s.clone();
        st.ids = match w.get("si").and_then(Value::as_array) {
            Some(si) => si.iter().map(|v| v.as_str().map_or_else(|| v.to_string(), String::from)).collect(),
            None => (0..s.len()).map(|i| format!("s:{i}")).collect(),
        };
        changed = true;
    }
    let mut answered = vec![];
    for y in list(w, "y") {
        let id = y[0].as_str().map_or_else(|| y[0].to_string(), String::from);
        let g = y[1].as_f64().unwrap_or(0.0);
        if st.answer(&id).is_none() {
            st.answer_claim(&id, g);
            answered.push((id, g));
            changed = true;
        }
    }
    for cl in list(w, "q").iter().chain(list(w, "a")) {
        st.hear_claim(cl.clone());
    }
    (Some(st), Merged { changed, answered })
}

/// `roomClaimOrder(a, b)`: the claim's own clock, then its id - the order a new seat judges what the last left.
pub fn room_claim_order(a: &Value, b: &Value) -> std::cmp::Ordering {
    let tm = |c: &Value| c.get("tm").and_then(Value::as_f64).unwrap_or(0.0);
    let d = tm(a) - tm(b);
    if d != 0.0 && !d.is_nan() {
        return if d < 0.0 { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
    }
    // JS compares strings by UTF-16 units
    id_of(a).encode_utf16().cmp(id_of(b).encode_utf16())
}

/// `judgeRoomClaim(state, baseLength, full, cl, admit)`: the seat's verdict on one claim or put - the count granted,
/// nought refused - and the state moved by it. `admit` is a put's gate (a piece no peer may be handed never lands).
pub fn judge_room_claim(
    state: &mut RoomState,
    base_length: usize,
    full: &[Option<f64>],
    cl: &Value,
    admit: &dyn Fn(&Value) -> bool,
) -> f64 {
    let id = id_of(cl);
    if let Some(g) = state.answer(&id) {
        return g;
    }
    let n = cl.get("n").and_then(Value::as_f64).unwrap_or(f64::NAN);
    let mut g = 0.0;
    let stale = cl.get("stale").is_some_and(truthy);
    if stale {
        // a claim on a base that is gone: refused
    } else if let Some(it) = cl.get("it") {
        if truthy(it) && admit(it) && state.stored.len() < LOOT_LIST_MAX && !state.ids.contains(&id) {
            state.stored.push(it.clone());
            state.ids.push(id.clone());
            g = 1.0;
        }
    } else if let Some(p) = cl.get("p").and_then(Value::as_f64) {
        if p < base_length as f64 && !state.taken.contains(&p) {
            let minted = (is_int(p) && p >= 0.0)
                .then(|| full.get(p as usize).copied().flatten())
                .flatten()
                .filter(|x| is_int(*x));
            let have = get_num(&state.counts, p).unwrap_or(minted.unwrap_or(1.0));
            g = js_min(n, have);
            if g >= have {
                state.taken.push(p);
                state.counts.retain(|(i, _)| *i != p);
            } else {
                set_num(&mut state.counts, p, have - g);
            }
        }
    } else {
        let sp = cl.get("sp").and_then(Value::as_str);
        if let Some(at) = sp.and_then(|sp| state.ids.iter().position(|i| i == sp)) {
            let have = piece_count(&state.stored[at]);
            g = js_min(n, have);
            if g >= have {
                state.stored.remove(at);
                state.ids.remove(at);
            } else if let Some(o) = state.stored[at].as_object_mut() {
                o.insert("stackCount".into(), json!(have - g));
            }
        }
    }
    state.answer_claim(&id, g);
    g
}

/// `Math.min(a, b)`: NaN when either is.
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `composeRoomView(base, full, state, personal, pending)`: the list a client holds for a container - the base pieces
/// left (a drawn-down stack at its count, written into `base` as the JS writes the live piece), the stored pieces, this
/// player's puts not yet landed, then its own pieces - and where each shared piece of it stands (`None` for the own).
pub fn compose_room_view(
    base: &mut [Value],
    full: &[Option<f64>],
    state: &RoomState,
    personal: &[Value],
    pending: Option<&Pending>,
) -> (Vec<Value>, Vec<Option<Seen>>) {
    let none = Pending::default();
    let pending = pending.unwrap_or(&none);
    let mut list = vec![];
    let mut seen = vec![];
    for (i, it) in base.iter_mut().enumerate() {
        let p = i as f64;
        if state.taken.contains(&p) {
            continue;
        }
        let counted = full.get(i).copied().flatten().filter(|x| is_int(*x));
        let left =
            get_num(&state.counts, p).unwrap_or(counted.unwrap_or(1.0)) - get_num(&pending.places, p).unwrap_or(0.0);
        if left <= 0.0 {
            continue;
        }
        if let (Some(f), Some(o)) = (counted, it.as_object_mut()) {
            o.insert("stackCount".into(), json!(left.min(f)));
        }
        seen.push(Some(Seen::Place { p, n: piece_count(it) }));
        list.push(it.clone());
    }
    let mut shown = |it: &Value, id: &str| {
        let out = pending.stored.iter().find(|(i, _)| i == id).map_or(0.0, |(_, n)| *n);
        let left = piece_count(it) - out;
        if left <= 0.0 {
            return;
        }
        let mut piece = it.clone();
        if let Some(o) = piece.as_object_mut() {
            o.insert("stackCount".into(), json!(left));
        } else {
            piece = json!({ "stackCount": left });
        }
        list.push(piece);
        seen.push(Some(Seen::Stored { sp: id.to_string(), n: left }));
    };
    for (k, it) in state.stored.iter().enumerate() {
        shown(it, state.ids.get(k).map_or("undefined", String::as_str));
    }
    for (it, id) in &pending.puts {
        shown(it, id);
    }
    for it in personal {
        list.push(it.clone());
        seen.push(None);
    }
    (list, seen)
}

fn terms_head(k: &str, st: &RoomState, h: Option<&str>) -> Map<String, Value> {
    let mut o = Map::new();
    o.insert("k".into(), json!(k));
    o.insert("g".into(), json!(st.terms.g));
    o.insert("lv".into(), json!(st.terms.lv));
    if st.terms.n.unwrap_or(1.0) > 1.0 {
        o.insert("n".into(), json!(st.terms.n));
    }
    o.insert("tm".into(), json!(st.terms.tm));
    if let Some(h) = h {
        o.insert("h".into(), json!(h));
    }
    o
}

/// `roomWord(k, state, h, stored, t, y, base)`: the room's word for a container as its seat says it.
pub fn room_word(
    k: &str,
    st: &RoomState,
    h: Option<&str>,
    stored: (&[Value], &[String]),
    t: Option<f64>,
    y: &[(String, f64)],
    base: Option<&[Value]>,
) -> Value {
    let mut x = st.taken.clone();
    x.sort_by(|a, b| a.total_cmp(b));
    let mut c: Vec<(f64, f64)> = st.counts.iter().filter(|(i, _)| !st.taken.contains(i)).copied().collect();
    c.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut o = terms_head(k, st, h);
    if let Some(b) = base {
        o.insert("b".into(), json!(b));
    }
    if !x.is_empty() {
        o.insert("x".into(), json!(x));
    }
    if !c.is_empty() {
        o.insert("c".into(), json!(c.iter().map(|(i, n)| json!([i, n])).collect::<Vec<_>>()));
    }
    o.insert("s".into(), json!(stored.0));
    o.insert("si".into(), json!(stored.1));
    if !y.is_empty() {
        o.insert("y".into(), json!(y.iter().map(|(i, g)| json!([i, g])).collect::<Vec<_>>()));
    }
    if let Some(t) = t.filter(|t| t.is_finite()) {
        o.insert("t".into(), json!(t));
    }
    Value::Object(o)
}

/// `claimWord(k, state, h, q, a, t, base)`: a claimer's word - its claims and puts in flight, never the room's state.
/// `a` is `{ id, it, tm }` each.
pub fn claim_word(
    k: &str,
    st: &RoomState,
    h: Option<&str>,
    q: &[Value],
    a: &[Value],
    t: Option<f64>,
    base: Option<&[Value]>,
) -> Value {
    let mut o = terms_head(k, st, h);
    if let Some(b) = base {
        o.insert("b".into(), json!(b));
    }
    if !q.is_empty() {
        o.insert("q".into(), json!(q));
    }
    if !a.is_empty() {
        let puts: Vec<Value> = a
            .iter()
            .map(|p| {
                let mut m = Map::new();
                for key in ["id", "it", "tm"] {
                    if let Some(v) = p.get(key) {
                        m.insert(key.into(), v.clone());
                    }
                }
                Value::Object(m)
            })
            .collect();
        o.insert("a".into(), json!(puts));
    }
    if let Some(t) = t.filter(|t| t.is_finite()) {
        o.insert("t".into(), json!(t));
    }
    Value::Object(o)
}
