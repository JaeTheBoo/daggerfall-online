//! A dungeon's searched object is its searcher's party's (`src/scenes/searchRoom.js`): whose a `srch:` word is, the strangers'
//! words kept unlanded (bounded, never stamped ahead of now) and read again at the object, the records this client
//! publishes, and the server's word of a search between its outcome and its find. The party lens, the room word's
//! law and the loot list's are the host's (`SearchHost`).

use serde_json::{json, Map, Value};

use crate::js::{strict_eq, stringify, truthy, utf16_len};

/// The most strangers' words one client keeps, and the most about any one object.
pub const SEARCH_FOREIGN_MAX: usize = 24;
pub const SEARCH_FOREIGN_PER_OBJECT: usize = 4;
/// A kept word's record stays under this many characters.
pub const SEARCH_FOREIGN_BYTES: usize = 4096;
/// src/systems/searchables.js `SEARCH_ACCT_MAX`.
pub const SEARCH_ACCT_MAX: usize = 128;
/// src/systems/searchables.js `SEARCH_LOOT_MAX`: an honest find's pieces at most.
pub const SEARCH_LOOT_MAX: usize = 4;
/// What a player reads when the realm did not answer what a search turned up.
pub const SEARCH_AWAY_TEXT: &str = "The realm did not answer. Search again in a moment.";

/// What a stranger's word holds as a find, by the host's laws.
#[derive(Clone, Debug, PartialEq)]
pub struct WordFind {
    /// src/systems/roomLoot.js `isRoomWord(rec) ? validRoomWord(rec) : null`: the birth's terms, or None for an older build's list.
    pub room: Option<Value>,
    /// The pieces: src/systems/peerWord.js `peerHanded` over the birth's `b` (or over loot.js `validLootList(rec.r)`), None for
    /// no honest list.
    pub items: Option<Vec<Value>>,
}

/// The host's seams: the party lens (src/systems/searchables.js), the room's clock and the word laws.
pub trait SearchHost {
    /// `searchAcctOfPeer(id)`: a live speaker's account.
    fn acct_of_peer(&self, id: &str) -> Option<String>;
    /// `searchKinOf(acct)`: "me" or "party", else None.
    fn kin_of(&self, acct: Option<&str>) -> Option<&'static str>;
    /// `searchToldBy(acct, name)`: the name the search is told by.
    fn told_by(&self, acct: Option<&str>, name: Option<&str>) -> Value;
    /// src/net/wire.js: a name the wire would carry (length 1..NAME_MAX and `sanitizeName(bn) === bn`).
    fn name_ok(&self, bn: &str) -> bool;
    /// `searchSelfAcct()` and `searchSelfName()`.
    fn self_acct(&self) -> Option<String>;
    fn self_name(&self) -> Option<String>;
    /// `host.wallNow()`: the room's clock, None with none.
    fn wall_now(&self) -> Option<f64>;
    /// `host.respawnDue(t, now)`: a word past the room's hour.
    fn respawn_due(&self, t: Option<&Value>, now: Option<f64>) -> bool;
    /// The find a word holds, by the room word's and the loot list's laws.
    fn word_find(&self, rec: &Value) -> WordFind;
}

/// Whose a word is (`whose`): the searcher's account, `kin` ("me" or "party"), the told name and the carried name.
#[derive(Clone, Debug, PartialEq)]
pub struct Whose {
    pub acct: Option<String>,
    pub kin: &'static str,
    pub who: Value,
    pub name: Option<String>,
}

impl Whose {
    /// As the JS writes it: `{ acct, kin, who, name }`.
    pub fn to_value(&self) -> Value {
        json!({ "acct": self.acct, "kin": self.kin, "who": self.who, "name": self.name })
    }
}

/// `createSearchRoom(host)`'s state.
#[derive(Clone, Debug, Default)]
pub struct SearchRoom {
    /// `${canon}|${searcher}` -> (the kept record, its speaker), oldest first.
    foreign: Vec<(String, Value, Option<String>)>,
    told: Option<Value>,
    served: bool,
}

/// `searcherOf(rec, from)`: the word's own `by`, else its live speaker's account.
fn searcher_of(h: &dyn SearchHost, rec: &Value, from: Option<&str>) -> Option<String> {
    match rec.get("by").and_then(Value::as_str) {
        Some(by) if !by.is_empty() && utf16_len(by) <= SEARCH_ACCT_MAX => Some(by.to_string()),
        _ => from
            .filter(|f| !f.is_empty())
            .and_then(|f| h.acct_of_peer(f))
            .filter(|a| !a.is_empty() && utf16_len(a) <= SEARCH_ACCT_MAX),
    }
}

/// `nameOf(rec)`: the searching character's name a word carries, where the wire would carry it.
fn name_of(h: &dyn SearchHost, rec: &Value) -> Option<String> {
    rec.get("bn").and_then(Value::as_str).filter(|bn| h.name_ok(bn)).map(str::to_string)
}

impl SearchRoom {
    /// `whose(rec, from)`: the word is mine or my party's, else None (a stranger's, or nobody's I can tell).
    pub fn whose(&self, h: &dyn SearchHost, rec: &Value, from: Option<&str>) -> Option<Whose> {
        let acct = searcher_of(h, rec, from);
        let kin = h.kin_of(acct.as_deref())?;
        let name = name_of(h, rec);
        let who = h.told_by(acct.as_deref(), name.as_deref());
        Some(Whose { acct, kin, who, name })
    }

    fn prune(&mut self, h: &dyn SearchHost) {
        let now = h.wall_now();
        self.foreign.retain(|(_, rec, _)| !h.respawn_due(rec.get("t"), now));
        let over = self.foreign.len().saturating_sub(SEARCH_FOREIGN_MAX);
        self.foreign.drain(..over);
    }

    /// `ours(canon, rec, from)`: whose a `srch:` word is when it is to be landed here; a stranger's honest find is
    /// kept unlanded (None either way then).
    pub fn ours(&mut self, h: &dyn SearchHost, canon: &str, rec: &Value, from: Option<&str>) -> Option<Whose> {
        if let Some(w) = self.whose(h, rec, from) {
            return Some(w);
        }
        let acct = searcher_of(h, rec, from);
        let name = name_of(h, rec);
        let WordFind { room, items } = h.word_find(rec);
        let items = items?;
        let b_len = room.as_ref().and_then(|r| r.get("b")).and_then(Value::as_array).map(Vec::len);
        if items.len() > SEARCH_LOOT_MAX || (room.is_some() && Some(items.len()) != b_len) {
            return None;
        }
        let now = h.wall_now().filter(|n| n.is_finite());
        let t = match rec.get("t").and_then(Value::as_f64).filter(|t| t.is_finite()) {
            Some(t) => Some(now.map_or(t, |n| t.min(n))),
            None => now,
        };
        let mut kept = Map::new();
        kept.insert("k".into(), json!(canon));
        match &room {
            Some(r) => {
                let g = |k: &str| r.get(k).cloned().unwrap_or(Value::Null);
                kept.insert("g".into(), g("g"));
                kept.insert("lv".into(), g("lv"));
                if crate::js::gt(r.get("n"), Some(&json!(1))) {
                    kept.insert("n".into(), g("n"));
                }
                kept.insert("tm".into(), g("tm"));
                kept.insert("h".into(), g("h"));
                kept.insert("b".into(), Value::Array(items));
            }
            None => {
                kept.insert("r".into(), Value::Array(items));
            }
        }
        if let Some(t) = t {
            kept.insert("t".into(), crate::js::number(t));
        }
        if let Some(a) = &acct {
            kept.insert("by".into(), json!(a));
        }
        if let Some(n) = &name {
            kept.insert("bn".into(), json!(n));
        }
        let kept = Value::Object(kept);
        if utf16_len(&stringify(&kept)) > SEARCH_FOREIGN_BYTES {
            return None;
        }
        let who = match (&acct, from) {
            (Some(a), _) => a.clone(),
            (None, Some(f)) => format!("peer:{f}"),
            (None, None) => "?".into(),
        };
        let k = format!("{canon}|{who}");
        let had = self.foreign.iter().find(|(x, _, _)| *x == k).map(|(_, r, _)| r);
        if room.is_some()
            && had.is_some_and(|had| strict_eq(had.get("h"), kept.get("h")) && strict_eq(had.get("g"), kept.get("g")))
        {
            return None;
        }
        self.foreign.retain(|(x, _, _)| *x != k);
        self.foreign.push((k, kept, from.map(str::to_string)));
        let head = format!("{canon}|");
        let about: Vec<String> =
            self.foreign.iter().filter(|(x, _, _)| x.starts_with(&head)).map(|(x, _, _)| x.clone()).collect();
        let drop = about.len().saturating_sub(SEARCH_FOREIGN_PER_OBJECT);
        self.foreign.retain(|(x, _, _)| !about[..drop].contains(x));
        self.prune(h);
        None
    }

    /// `adopt(i, land)`: the words kept about `srch:<i>` that are mine or my party's now, let go to `land`.
    pub fn adopt(&mut self, h: &dyn SearchHost, i: f64, land: &mut dyn FnMut(&Value, Option<&str>)) {
        let head = format!("srch:{}|", crate::js::number_to_string(i));
        let mut k = 0;
        while k < self.foreign.len() {
            let (key, rec, from) = &self.foreign[k];
            if key.starts_with(&head) && self.whose(h, rec, from.as_deref()).is_some() {
                let (_, rec, from) = self.foreign.remove(k);
                land(&rec, from.as_deref());
            } else {
                k += 1;
            }
        }
    }

    /// `mine()`: the searcher a search of mine names, `{ by, bn }`.
    pub fn mine(h: &dyn SearchHost) -> Value {
        json!({ "by": h.self_acct(), "bn": h.self_name() })
    }

    /// `fields(sb)`: the searcher's account and character's name a searchable carries into its record.
    pub fn fields(h: &dyn SearchHost, sb: &Value) -> Value {
        let mut m = Map::new();
        if let Some(by) = sb.get("by").and_then(Value::as_str).filter(|b| !b.is_empty()) {
            m.insert("by".into(), json!(by));
        }
        // the name rides with any truthy `by`, as the JS's spread does
        if name_of(h, sb).is_some() && truthy(sb.get("by")) {
            m.insert("bn".into(), sb["bn"].clone());
        }
        Value::Object(m)
    }

    /// `records(judged)`: the strangers' words still inside the room's hour, but those a state is held for.
    pub fn records(&mut self, h: &dyn SearchHost, judged: &dyn Fn(&str) -> bool) -> Vec<Value> {
        self.prune(h);
        self.foreign
            .iter()
            .filter(|(_, rec, _)| !judged(rec.get("k").and_then(Value::as_str).unwrap_or("")))
            .map(|(_, rec, _)| rec.clone())
            .collect()
    }

    /// `outcomeOf(sb, ...)`: the server's word of the search (`told`, src/systems/stockLists.js searchToldOf) for its outcome's
    /// roll: `{ graveyard, served }`, `{ graveyard }` in a graveyard, else None.
    pub fn outcome_of(&mut self, told: Option<Value>, graveyard: bool) -> Option<Value> {
        self.served = told.is_some();
        self.told = told;
        match &self.told {
            Some(t) => Some(json!({ "graveyard": graveyard, "served": t })),
            None => graveyard.then(|| json!({ "graveyard": true })),
        }
    }

    /// `findOf()`: the server's find of the search acted out, once.
    pub fn find_of(&mut self) -> Option<Value> {
        self.told.take().and_then(|t| t.get("items").filter(|v| !v.is_null()).cloned())
    }

    /// `own()`: whether the search just acted out was the server's (its find said to no room), asked once.
    pub fn own(&mut self) -> bool {
        self.told = None;
        std::mem::take(&mut self.served)
    }
}

/// `waits`' gate before the ask (src/systems/stockLists.js searchAsks): a fresh search of a thing not resting and not locked.
/// `cooldown_left` searchCooldownLeft, `locked` the searchable's lock over 0 and `picked` isPicked.
pub fn search_waits(sb: Option<&Value>, mode: &str, cooldown_left: f64, picked: bool) -> bool {
    let Some(sb) = sb.filter(|v| crate::js::truthy(Some(v))) else { return false };
    if mode == "info" || cooldown_left > 0.0 {
        return false;
    }
    !(crate::js::gt(sb.get("lock"), Some(&json!(0))) && !picked)
}

/// The source a waiting search asks the server with: `{ k: 'search', i, sk, gy? }`.
pub fn search_source(i: f64, sb: &Value, graveyard: bool) -> Value {
    let mut m = Map::new();
    m.insert("k".into(), json!("search"));
    m.insert("i".into(), crate::js::number(i));
    m.insert("sk".into(), sb.get("kind").cloned().unwrap_or(Value::Null));
    if graveyard {
        m.insert("gy".into(), json!(1));
    }
    Value::Object(m)
}
