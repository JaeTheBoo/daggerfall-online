//! The client's link to its site's dragon fight (`src/net/dragon/dragonLink.js`, client only): the fight's state
//! folded word by word, the receipts by watch and place, and a refusal said once until the fight is left.

use serde_json::{json, Map, Value};

use super::brain::{BLOW_KEEP_MS, DRAGON_BLOWS_KEPT};
use super::law::dragon_site_key;
use super::receipt::read_dragon_receipt;

/// `DRAGON_STATE_EMPTY`: nothing heard yet.
pub fn dragon_state_empty() -> Value {
    json!({
        "w": null, "b": 0, "sx": 0, "sz": 0, "ph": 1, "hp": 0, "max": 0, "md": 0, "ma": 0, "mu": 0, "sh": 0,
        "legs": [], "blows": [], "n": 0, "lv": 0, "op": 0, "fell": null, "gone": null, "heardAt": 0,
    })
}

fn f(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}
/// `a === b` for two fields (numbers by value; `undefined` only equals `undefined`).
fn eqv(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        _ => a == b,
    }
}
/// JS truthiness of a field (`undefined` false).
fn truthy(v: Option<&Value>) -> bool {
    v.is_some_and(crate::raid::claims::truthy)
}

/// `sameDragonSite`: is a word of this site (its native point to the whole unit)?
pub fn same_dragon_site(a: Option<(f64, f64)>, b: &Value) -> bool {
    let Some((ax, az)) = a else { return false };
    match (f(b, "sx"), f(b, "sz")) {
        (Some(bx), Some(bz)) if bx.is_finite() && bz.is_finite() => dragon_site_key(ax, az) == dragon_site_key(bx, bz),
        _ => false,
    }
}

/// A blow kept while it can still land or linger, the newest DRAGON_BLOWS_KEPT.
fn keep(blows: &[Value], now: f64) -> Value {
    let kept: Vec<Value> = blows
        .iter()
        .filter(|q| {
            let sp = q.get("sp").and_then(Value::as_f64).unwrap_or(0.0);
            now < f(q, "at").unwrap_or(f64::NAN) + sp + BLOW_KEEP_MS
        })
        .cloned()
        .collect();
    let from = kept.len().saturating_sub(DRAGON_BLOWS_KEPT);
    Value::Array(kept[from..].to_vec())
}

/// Sets `k` from a field, or drops it where the field is `undefined`.
fn put(m: &mut Map<String, Value>, k: &str, v: Option<&Value>) {
    match v {
        Some(v) => {
            m.insert(k.into(), v.clone());
        }
        None => {
            m.remove(k);
        }
    }
}

/// `foldDragon`: one word folded in. `st` replaces everything; the rest move their own fields; a word before any whole
/// state, or of another watch, changes nothing; a blow already held is never taken twice.
pub fn fold_dragon(s: &Value, w: &Value, now: f64) -> Value {
    if w.is_null() {
        return s.clone();
    }
    let k = w.get("k").and_then(Value::as_str).unwrap_or("");
    let arr = |v: Option<&Value>| v.and_then(Value::as_array).cloned().unwrap_or_default();
    if k == "st" {
        let ma = match f(w, "ma").filter(|x| x.is_finite()) {
            Some(_) => w["ma"].clone(),
            None if eqv(s.get("w"), w.get("w")) && eqv(s.get("md"), w.get("md")) => {
                s.get("ma").cloned().unwrap_or(json!(0))
            }
            None => json!(0),
        };
        let mut m = Map::new();
        for (to, from) in
            [("w", "w"), ("b", "b"), ("sx", "sx"), ("sz", "sz"), ("ph", "ph"), ("hp", "h"), ("max", "m"), ("md", "md")]
        {
            put(&mut m, to, w.get(from));
        }
        m.insert("ma".into(), ma);
        for k in ["mu", "sh"] {
            put(&mut m, k, w.get(k));
        }
        m.insert("legs".into(), Value::Array(arr(w.get("legs"))));
        m.insert("blows".into(), keep(&arr(w.get("blows")), now));
        for k in ["n", "lv", "op", "fell", "gone"] {
            put(&mut m, k, w.get(k));
        }
        m.insert("heardAt".into(), json!(now));
        return Value::Object(m);
    }
    if s.get("w").is_none_or(Value::is_null) || !eqv(w.get("w"), s.get("w")) {
        return s.clone();
    }
    let mut out = s.as_object().cloned().unwrap_or_default();
    let heard = |m: &mut Map<String, Value>| {
        m.insert("heardAt".into(), json!(now));
    };
    match k {
        "mv" => {
            out.insert("legs".into(), Value::Array(arr(w.get("legs"))));
            heard(&mut out);
        }
        "atk" => {
            let blows = arr(s.get("blows"));
            if blows.iter().any(|q| eqv(q.get("i"), w.get("i"))) {
                return s.clone();
            }
            let mut b = Map::new();
            for k in ["i", "a", "at", "wu", "s"] {
                put(&mut b, k, w.get(k));
            }
            if truthy(w.get("sp")) {
                put(&mut b, "sp", w.get("sp"));
            }
            let mut all = blows;
            all.push(Value::Object(b));
            out.insert("blows".into(), keep(&all, now));
            heard(&mut out);
        }
        "hp" => {
            put(&mut out, "hp", w.get("h"));
            put(&mut out, "max", w.get("m"));
            if let Some(n) = w.get("n") {
                out.insert("n".into(), n.clone());
            }
            heard(&mut out);
        }
        "ph" => {
            put(&mut out, "ph", w.get("n"));
            put(&mut out, "sh", w.get("until"));
            heard(&mut out);
        }
        "md" => {
            put(&mut out, "md", w.get("m"));
            put(&mut out, "ma", w.get("at"));
            put(&mut out, "mu", w.get("until"));
            heard(&mut out);
        }
        "fell" => {
            if let Some(fell) = s.get("fell").filter(|x| truthy(Some(x))) {
                if truthy(w.get("dm")) && !truthy(fell.get("dm")) {
                    let mut fl = fell.as_object().cloned().unwrap_or_default();
                    put(&mut fl, "dm", w.get("dm"));
                    out.insert("fell".into(), Value::Object(fl));
                    return Value::Object(out);
                }
                return s.clone();
            }
            let mut fl = Map::new();
            for k in ["at", "top", "n"] {
                put(&mut fl, k, w.get(k));
            }
            if truthy(w.get("dm")) {
                put(&mut fl, "dm", w.get("dm"));
            }
            out.insert("fell".into(), Value::Object(fl));
            out.insert("hp".into(), json!(0));
            out.insert("blows".into(), json!([]));
            heard(&mut out);
        }
        "gone" => {
            put(&mut out, "gone", w.get("at"));
            out.insert("blows".into(), json!([]));
            heard(&mut out);
        }
        _ => return s.clone(),
    }
    Value::Object(out)
}

/// This machine's site for the dragon the clock is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MySite {
    pub w: f64,
    pub sx: f64,
    pub sz: f64,
}

/// What a word asks of the host: a refusal to say once, or a new receipt.
#[derive(Clone, Debug, PartialEq)]
pub enum LinkEvent {
    Say(String),
    Receipt(String),
}

/// `createDragonLink`'s state: the fight's, the receipts by `watch|place`, the refusals said, and the watch the game
/// server rolls my blows on.
#[derive(Clone, Debug)]
pub struct DragonLink {
    state: Value,
    receipts: Vec<(String, String)>,
    refused: Vec<String>,
    served_w: f64,
}

impl Default for DragonLink {
    fn default() -> Self {
        DragonLink { state: dragon_state_empty(), receipts: Vec::new(), refused: Vec::new(), served_w: -1.0 }
    }
}

impl DragonLink {
    pub fn new() -> Self {
        Self::default()
    }

    /// A word from the cell or the hub; `site` mine now, `now` the clock.
    pub fn word(&mut self, w: &Value, site: Option<MySite>, now: f64) -> Option<LinkEvent> {
        if w.is_null() {
            return None;
        }
        match w.get("k").and_then(Value::as_str) {
            Some("no") => {
                let m =
                    w.get("m").map(|m| m.as_str().map_or_else(|| m.to_string(), str::to_string)).unwrap_or_default();
                if self.refused.contains(&m) {
                    return None;
                }
                self.refused.push(m.clone());
                return Some(LinkEvent::Say(m));
            }
            Some("rcpt") => {
                let r = w.get("r").cloned().unwrap_or(Value::Null);
                let c = read_dragon_receipt(&r)?;
                let p = c.get("p").map_or_else(|| "-1".into(), |p| crate::js::num_str(p.as_f64().unwrap_or(f64::NAN)));
                let key = format!("{}|{p}", crate::js::num_str(c["q"].as_f64().unwrap_or(f64::NAN)));
                if self.receipts.iter().any(|(k, _)| *k == key) {
                    return None;
                }
                let r = r.as_str().unwrap_or("").to_string();
                self.receipts.push((key, r.clone()));
                return Some(LinkEvent::Receipt(r));
            }
            _ => {}
        }
        let mine = site?;
        if f(w, "w") != Some(mine.w) || !same_dragon_site(Some((mine.sx, mine.sz)), w) {
            return None;
        }
        self.state = fold_dragon(&self.state, w, now);
        if w.get("k").and_then(Value::as_str) == Some("st") && f(w, "bb") == Some(1.0) {
            self.served_w = mine.w;
        }
        None
    }
    /// The fight's state.
    pub fn state(&self) -> &Value {
        &self.state
    }
    /// Whether the game server rolls my blows on this watch's dragon.
    pub fn served(&self) -> bool {
        self.served_w >= 0.0 && f(&self.state, "w") == Some(self.served_w)
    }
    /// A receipt by watch and place (-1 one from before places).
    pub fn receipt(&self, w: f64, p: f64) -> Option<&str> {
        let key = format!("{}|{}", crate::js::num_str(w), crate::js::num_str(p));
        self.receipts.iter().find(|(k, _)| *k == key).map(|(_, r)| r.as_str())
    }
    /// Out of its fight: the state forgotten, a refusal said again next time.
    pub fn leave(&mut self) {
        self.state = dragon_state_empty();
        self.refused.clear();
        self.served_w = -1.0;
    }
}
