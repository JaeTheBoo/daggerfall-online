//! The captain's ledger as it lives (src/systems/naval/captainLedger.js `createCaptainLedger`): the log's counts, each
//! crown's regard and the rank changes it makes, the letter of marque, the harbour contracts held and moved by the
//! sea's events, the treasure charts, the day's dealing at each exchange, the Eltheric record, the captain's sky, and
//! the save's three doors. The ledger's pure rules (ranks, perks, `standingFor`, `newLog`, `wayOutOf`, the season's
//! and departure's restores) stay in dfo-sysb `naval::captain_ledger`, and the captain's level and sky in dfo-sysb
//! `naval::captain_tree`; this module holds the state machine those left out. The board's three it needs are ported
//! here too (src/systems/naval/harbourBoard.js `advance`, `expired`, `restoreContract`).
//!
//! CLIENT-DECIDES: src/systems/naval/captainLedger.js:311 (`deed`): the client moves a crown's regard from its own
//! fights. src/systems/naval/captainLedger.js:396 (`contractEvent`) and :427 (`expireContracts`): the client ends a
//! harbour contract and pays its purse into the log. The server would need each ship's end and each contract's
//! record to decide these itself.
//!
//! The contracts and charts stay JSON values, as the board and the save hand them over. A key the JS reads through
//! `in` (a trade, a log field) is matched against the log's own keys only; a prototype name such as "constructor"
//! counts nothing here.

use std::collections::HashSet;

use dfo_js::{num_str, round, sort_by, to_int32, to_uint32};
use dfo_sysb::naval::captain_ledger::{
    crown_rank_of, new_ether, new_log, next_rank_of, restore_departed, restore_season, standing_for, way_out_of,
    CrownRank, BOARD_TAKEN_MAX, CHARTS_MAX, CHARTS_RAISED_KEEP, CROWN_STANDING_MAX, CROWN_STANDING_MIN,
    DEALT_PORTS_MAX, ETHER_CHARTED_MAX, ETHER_FLEETS_KEEP, ETHER_HARVEST_KEEP, ETHER_WRACK_KEEP, LEGEND_STANDING,
    LOG_CONTRACTS, LOG_LIST_MAX, LOG_TRADES, MARQUE_UNTIL_MAX, SAILED_MAX_M, SEA_DEEPEST_MAX,
};
use dfo_sysb::naval::captain_tree::{captain_of, held_stars, star_stats, Captain, Stats, CAPTAIN_STATS};
use serde_json::{json, Map, Value};

/// The crowns of the Bay with their rulers (src/systems/naval/navalShips.js `CROWNS`).
pub const CROWNS: [(&str, &str); 3] = [("Daggerfall", "Gothryd"), ("Wayrest", "Eadwyre"), ("Sentinel", "Akorithi")];
/// The most a board posts at once (src/systems/naval/harbourBoard.js `CONTRACTS_MAX`).
pub const CONTRACTS_MAX: usize = 3;
/// A contract failed, and one given up (harbourBoard.js `STANDING_FAILED`, `STANDING_ABANDONED`).
pub const STANDING_FAILED: f64 = -3.0;
pub const STANDING_ABANDONED: f64 = -1.0;
/// A saved contract's purse and regard bounds (harbourBoard.js `BOARD_PAY_MAX`, `BOARD_STANDING_MAX`).
pub const BOARD_PAY_MAX: f64 = 1e6;
pub const BOARD_STANDING_MAX: f64 = 60.0;
const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

// ── the JS reads the ledger leans on ──

/// A JSON number for a save: NaN and the infinities write as null (JSON.stringify's).
fn jnum(x: f64) -> Value {
    if x.is_finite() {
        Value::from(x)
    } else {
        Value::Null
    }
}
/// `Number.isFinite(v)`: a number, and finite (no coercion).
fn fin(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite())
}
fn is_int(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0
}
/// JS `Number(v)` (undefined reads NaN).
pub(crate) fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => dfo_items::js::string_to_number(s),
        Some(Value::Array(a)) => match a.as_slice() {
            [] | [Value::Null] => 0.0,
            [x @ (Value::Number(_) | Value::String(_) | Value::Array(_))] => to_number(Some(x)),
            _ => f64::NAN,
        },
        Some(Value::Object(_)) => f64::NAN,
    }
}
fn or0(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}
/// `v | 0`.
pub(crate) fn int32(v: Option<&Value>) -> f64 {
    f64::from(to_int32(to_number(v)))
}
pub(crate) fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
/// `a === b` for two values read off JSON (two objects are never the same one).
fn strict(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Null), Some(Value::Null)) => true,
        (Some(Value::Bool(x)), Some(Value::Bool(y))) => x == y,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::String(x)), Some(Value::String(y))) => x == y,
        _ => false,
    }
}
/// JS `String(v)` for a primitive.
pub(crate) fn js_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(a) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { js_string(x) }).collect::<Vec<_>>().join(",")
        }
        Value::Object(_) => "[object Object]".into(),
    }
}
fn len16(s: &str) -> usize {
    s.encode_utf16().count()
}
/// `s.slice(0, n)` in UTF-16 units.
fn slice16(s: &str, n: usize) -> String {
    String::from_utf16_lossy(&s.encode_utf16().take(n).collect::<Vec<_>>())
}
/// `whole(v, max)`: a count kept whole, in 0..max; anything not a finite number is none.
fn whole(v: Option<&Value>) -> f64 {
    fin(v).map_or(0.0, whole_f)
}
fn whole_f(x: f64) -> f64 {
    if x.is_finite() {
        x.floor().clamp(0.0, MAX_SAFE)
    } else {
        0.0
    }
}
/// `list.slice(-n)`.
fn last_n<T>(mut v: Vec<T>, n: usize) -> Vec<T> {
    if v.len() > n {
        v.drain(..v.len() - n);
    }
    v
}
/// `[...new Set(list)]`, first kept.
fn uniq<T: PartialEq>(v: Vec<T>) -> Vec<T> {
    let mut out: Vec<T> = Vec::new();
    for x in v {
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out
}
/// Whether `k` is an array index, which a JS object lists first, by number.
fn is_index(k: &str) -> bool {
    k.parse::<u32>().is_ok_and(|n| n != u32::MAX && n.to_string() == k)
}
/// `Object.entries(o)` of a JSON object or array, in JS order (anything else none).
fn entries(v: Option<&Value>) -> Vec<(String, &Value)> {
    match v {
        Some(Value::Object(m)) => {
            let mut e: Vec<(String, &Value)> = m.iter().map(|(k, v)| (k.clone(), v)).collect();
            js_order(&mut e);
            e
        }
        Some(Value::Array(a)) => a.iter().enumerate().map(|(i, v)| (i.to_string(), v)).collect(),
        _ => Vec::new(),
    }
}
fn js_order<T>(e: &mut [(String, T)]) {
    // a stable sort: indices first by number, the rest kept in their order
    e.sort_by_key(|(k, _)| if is_index(k) { (0, k.parse::<u64>().unwrap_or(0)) } else { (1, 0) });
}

/// A JS object's own keys and values: insertion order, listed in JS order.
#[derive(Debug, Clone, PartialEq)]
pub struct JsMap<T>(Vec<(String, T)>);
impl<T: Clone> Default for JsMap<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}
impl<T: Clone> JsMap<T> {
    pub fn get(&self, k: &str) -> Option<&T> {
        self.0.iter().find(|(x, _)| x == k).map(|(_, v)| v)
    }
    fn set(&mut self, k: &str, v: T) {
        match self.0.iter_mut().find(|(x, _)| x == k) {
            Some(e) => e.1 = v,
            None => self.0.push((k.to_string(), v)),
        }
    }
    fn remove(&mut self, k: &str) {
        self.0.retain(|(x, _)| x != k);
    }
    /// The entries in JS order.
    pub fn list(&self) -> Vec<(String, T)> {
        let mut e = self.0.clone();
        js_order(&mut e);
        e
    }
    fn len(&self) -> usize {
        self.0.len()
    }
}
fn counts_json(m: &JsMap<f64>) -> Value {
    Value::Object(m.list().into_iter().map(|(k, v)| (k, jnum(v))).collect())
}

// ── the board's three ──

/// What a sea event does to a held contract (harbourBoard.js `advance`): "done", "failed", "void", or `None` (its
/// progress moved or not, in `c.done`). Mutates `c` as the JS does.
pub fn advance(c: &mut Value, ev: &Value) -> Option<&'static str> {
    if !c.is_object() || !truthy(Some(ev)) {
        return None;
    }
    let ty = ev.get("type").and_then(Value::as_str);
    if ty == Some("settled") {
        return strict(ev.get("id"), c.get("id")).then_some("done");
    }
    let count = |c: &mut Value| {
        let done = int32(c.get("done")) + 1.0;
        c["done"] = jnum(done);
        (done >= int32(c.get("need"))).then_some("done")
    };
    match c.get("kind").and_then(Value::as_str) {
        Some("bounty") => {
            if !strict(ev.get("bounty"), c.get("id")) {
                None
            } else {
                match ty {
                    Some("end") => Some("done"),
                    Some("lost") => Some("void"),
                    _ => None,
                }
            }
        }
        Some("hunt") => {
            let act = ev.get("act").and_then(Value::as_str);
            (ty == Some("end")
                && ev.get("faction").and_then(Value::as_str) == Some("pirate")
                && strict(ev.get("crown"), c.get("crown"))
                && matches!(act, Some("sink" | "board")))
            .then(|| count(c))
            .flatten()
        }
        Some("survey") => {
            if ty != Some("study") || !strict(ev.get("crown"), c.get("crown")) {
                return None;
            }
            if let Some(seed) = fin(ev.get("seed")) {
                let seed = Value::from(to_uint32(seed));
                if !c.get("seen").is_some_and(|s| !s.is_null()) {
                    c["seen"] = json!([]);
                }
                // `includes` on whatever `seen` holds: an array's items, a string's never a number
                let seen = &mut c["seen"];
                if seen.as_array().is_some_and(|a| a.iter().any(|x| strict(Some(x), Some(&seed)))) {
                    return None;
                }
                if let Some(a) = seen.as_array_mut() {
                    a.push(seed);
                }
            }
            count(c)
        }
        Some("salvage") => (ty == Some("haul") && strict(ev.get("site"), c.get("id"))).then(|| count(c)).flatten(),
        Some("delivery") => {
            let to_key = c.get("to").and_then(|t| t.get("key"));
            if ty == Some("unported") {
                return strict(ev.get("port"), to_key).then_some("void");
            }
            let boat = c.get("boat");
            if boat.is_none_or(Value::is_null) || !strict(ev.get("boat"), boat) {
                return None;
            }
            if ty == Some("wrecked") {
                return Some("failed");
            }
            (ty == Some("berth") && strict(ev.get("port"), to_key)).then_some("done")
        }
        _ => None,
    }
}

/// Whether a contract's term is out at `now` (harbourBoard.js `expired`).
pub fn expired(c: &Value, now: f64) -> bool {
    now.is_finite() && now >= to_number(c.get("until"))
}

/// A contract from a save, or `None` for one that cannot be one (harbourBoard.js `restoreContract`).
pub fn restore_contract(c: &Value) -> Option<Value> {
    let kind = c.get("kind").and_then(Value::as_str).filter(|k| LOG_CONTRACTS.contains(k))?;
    c.get("id").and_then(Value::as_str)?;
    c.get("crown").and_then(Value::as_str)?;
    let pay = fin(c.get("until")).and(fin(c.get("days"))).and(fin(c.get("pay")))?;
    let at =
        |t: Option<&Value>| fin(t.and_then(|t| t.get("px"))).is_some() && fin(t.and_then(|t| t.get("py"))).is_some();
    if matches!(kind, "bounty" | "salvage") && !at(c.get("target")) {
        return None;
    }
    if kind == "delivery" && !c.get("to").and_then(|t| t.get("key")).is_some_and(Value::is_string) {
        return None;
    }
    let range = match kind {
        "hunt" => Some((2.0, 4.0)),
        "salvage" | "survey" => Some((3.0, 5.0)),
        _ => None,
    };
    let need = fin(c.get("need"));
    if let Some((lo, hi)) = range {
        if !need.is_some_and(|n| is_int(n) && n >= lo && n <= hi) {
            return None;
        }
    }
    let mut out = c.clone();
    let o = out.as_object_mut()?;
    o.insert("pay".into(), jnum(round(pay).clamp(0.0, BOARD_PAY_MAX)));
    o.insert("standing".into(), jnum(round(or0(to_number(c.get("standing")))).clamp(0.0, BOARD_STANDING_MAX)));
    let most = if range.is_some() { need.unwrap_or(0.0) } else { 0.0 };
    o.insert("done".into(), jnum(int32(c.get("done")).min(most).max(0.0)));
    if kind == "survey" {
        let seen: Vec<f64> = c
            .get("seen")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|x| fin(Some(x)))
            .filter(|x| is_int(*x) && *x >= 0.0 && *x <= 4_294_967_295.0)
            .collect();
        let seen = uniq(seen);
        let n = need.unwrap_or(0.0) as usize;
        o.insert("seen".into(), Value::Array(seen.into_iter().take(n).map(jnum).collect()));
    } else {
        o.remove("seen");
    }
    Some(out)
}

// ── the ledger ──

/// A rank crossed with a crown: `{ crown, from, to }`.
#[derive(Debug, Clone, PartialEq)]
pub struct RankChange {
    pub crown: String,
    pub from: CrownRank,
    pub to: CrownRank,
}

/// A crown's row on the Captain page (the ledger's `crowns()`).
#[derive(Debug, Clone, PartialEq)]
pub struct CrownRow {
    pub crown: &'static str,
    pub ruler: &'static str,
    pub standing: f64,
    pub rank: CrownRank,
    pub next: Option<(CrownRank, f64)>,
}

/// What a sea event did to the contracts held: each list in the order the ledger met them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ContractMoves {
    pub done: Vec<Value>,
    pub failed: Vec<Value>,
    pub moved: Vec<Value>,
    pub voided: Vec<Value>,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Ether {
    charted: Vec<String>,
    charted_set: HashSet<String>,
    legends: JsMap<f64>,
    harvested: JsMap<f64>,
    from: Option<(f64, f64)>,
    crossings: f64,
    heard: Vec<String>,
    season: Option<[f64; 3]>,
    fleets: Vec<f64>,
    wrack: Vec<String>,
}
impl Ether {
    fn json(&self) -> Value {
        json!({
            "charted": self.charted,
            "legends": counts_json(&self.legends),
            "harvested": counts_json(&self.harvested),
            "from": self.from.map_or(Value::Null, |(px, py)| json!({ "px": px, "py": py })),
            "crossings": jnum(self.crossings),
            "heard": self.heard,
            "season": self.season.map_or(Value::Null, |[n, d, l]| json!({ "n": n, "deepest": d, "legends": l })),
            "fleets": self.fleets.iter().map(|x| jnum(*x)).collect::<Vec<_>>(),
            "wrack": self.wrack,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Dealt {
    day: f64,
    at: JsMap<(JsMap<f64>, JsMap<f64>)>,
}

/// THE LEDGER (src/systems/naval/captainLedger.js `createCaptainLedger`).
#[derive(Debug, Clone)]
pub struct CaptainLedger {
    log: Value,
    standing: [f64; 3],
    marque: Option<(String, f64)>,
    /// The contracts held, each with its own serial (the JS's object identity).
    contracts: Vec<(u64, Value)>,
    serial: u64,
    taken: Vec<Value>,
    dealt: Option<Dealt>,
    charts: Vec<Value>,
    raised: Vec<String>,
    ether: Ether,
    tree: Vec<&'static str>,
    stats: Stats,
    rank_changes: Vec<RankChange>,
}

impl Default for CaptainLedger {
    fn default() -> Self {
        Self::new()
    }
}

fn crown_index(crown: Option<&Value>) -> Option<usize> {
    let c = crown?.as_str()?;
    CROWNS.iter().position(|(n, _)| *n == c)
}
fn tree_json(t: &[&str]) -> Value {
    Value::Array(t.iter().map(|s| Value::from(*s)).collect())
}

impl CaptainLedger {
    pub fn new() -> Self {
        let tree = vec!["helm"];
        Self {
            log: new_log(),
            standing: [0.0; 3],
            marque: None,
            contracts: Vec::new(),
            serial: 0,
            taken: Vec::new(),
            dealt: None,
            charts: Vec::new(),
            raised: Vec::new(),
            ether: Ether::default(),
            stats: star_stats(&tree_json(&tree)),
            tree,
            rank_changes: Vec::new(),
        }
    }

    /// The log (the `log` getter).
    pub fn log(&self) -> &Value {
        &self.log
    }
    fn log_n(&self, k: &str) -> f64 {
        self.log.get(k).and_then(Value::as_f64).unwrap_or(0.0)
    }
    /// A crown's standing; none for a name that is no crown's.
    pub fn standing(&self, crown: &Value) -> f64 {
        crown_index(Some(crown)).map_or(0.0, |i| self.standing[i])
    }
    pub fn rank(&self, crown: &Value) -> CrownRank {
        crown_rank_of(self.standing(crown))
    }
    /// Every crown's standing and rank, in CROWNS' order.
    pub fn crowns(&self) -> Vec<CrownRow> {
        CROWNS
            .iter()
            .zip(self.standing)
            .map(|(&(crown, ruler), s)| CrownRow {
                crown,
                ruler,
                standing: s,
                rank: crown_rank_of(s),
                next: next_rank_of(s),
            })
            .collect()
    }

    /// A crown's regard moved by `n`, kept in its band; the rank it crossed into said back.
    pub fn regard(&mut self, crown: &Value, n: f64) -> Option<RankChange> {
        let i = crown_index(Some(crown))?;
        if !n.is_finite() || n == 0.0 {
            return None;
        }
        let before = crown_rank_of(self.standing[i]);
        self.standing[i] = round(self.standing[i] + n).clamp(CROWN_STANDING_MIN, CROWN_STANDING_MAX);
        let after = crown_rank_of(self.standing[i]);
        if after.rank == before.rank {
            return None;
        }
        let change = RankChange { crown: CROWNS[i].0.into(), from: before, to: after };
        self.rank_changes.push(change.clone());
        Some(change)
    }

    /// A ship's fate at the captain's hands (`deed`): `opts` the JS's `{ crown, marque, trade, legend }`.
    pub fn deed(&mut self, act: &str, cls: &Value, opts: &Value) -> Vec<RankChange> {
        let opt = |k: &str| opts.get(k).filter(|v| !v.is_null());
        let (crown, under, trade, legend) = (opt("crown"), opt("marque"), opt("trade"), opt("legend"));
        let mut changes = Vec::new();
        let kind = trade.or_else(|| cls.get("faction").filter(|v| !v.is_null()));
        let trade_key = kind.and_then(Value::as_str).filter(|k| LOG_TRADES.contains(k));
        if let Some(k) = trade_key {
            let book = match act {
                "sink" => Some("sunk"),
                "board" => Some("taken"),
                _ => None,
            };
            if let Some(b) = book {
                let n = self.log[b][k].as_f64().unwrap_or(0.0) + 1.0;
                self.log[b][k] = jnum(n);
            }
        }
        if act == "repel" {
            self.log["repelled"] = jnum(self.log_n("repelled") + 1.0);
        }
        if truthy(legend) && (act == "sink" || act == "board") {
            let legend = legend.cloned().unwrap_or(Value::Null);
            let list = self.log["legends"].as_array_mut().expect("the log's legends");
            if !list.iter().any(|x| strict(Some(x), Some(&legend))) {
                list.push(legend);
                if list.len() > LOG_LIST_MAX {
                    list.remove(0);
                }
                for (c, _) in CROWNS {
                    if let Some(ch) = self.regard(&Value::from(c), LEGEND_STANDING) {
                        changes.push(ch);
                    }
                }
                return changes;
            }
        }
        if trade.and_then(Value::as_str) == Some("ether") {
            return changes;
        }
        let faction = cls.get("faction").and_then(Value::as_str);
        let cargo = cls.get("cargo").filter(|v| !v.is_null()).map(|v| to_number(Some(v)));
        let n = if cls.is_object() { standing_for(act, faction, cargo, truthy(under)) } else { 0.0 };
        let to = under.or(crown);
        if truthy(to) && n != 0.0 && !n.is_nan() {
            if let Some(ch) = self.regard(to.unwrap_or(&Value::Null), n) {
                changes.push(ch);
            }
        }
        changes
    }

    /// A count of the log's moved (`note`); `n` `None` is the JS's default of one.
    pub fn note(&mut self, field: &Value, n: Option<f64>) {
        let n = n.unwrap_or(1.0);
        if !n.is_finite() || n <= 0.0 {
            return;
        }
        let Some(f) = field.as_str() else { return };
        if LOG_CONTRACTS.contains(&f) {
            let was = self.log["contracts"][f].as_f64().unwrap_or(0.0);
            self.log["contracts"][f] = jnum(was + n.floor());
            return;
        }
        if f != "deepest" && f != "sailed" && self.log.get(f).is_some_and(Value::is_number) {
            self.log[f] = jnum(whole_f(self.log_n(f) + n));
        }
    }
    /// The way made at a helm (metres).
    pub fn sailed(&mut self, m: f64) {
        if m.is_finite() && m > 0.0 && m < 1e5 {
            self.log["sailed"] = jnum(self.log_n("sailed") + m);
        }
    }
    /// The season's figures holding world day `day`, begun afresh in a new season; `None` before the kept one.
    fn season_at(&mut self, day: f64) -> Option<&mut [f64; 3]> {
        if !day.is_finite() {
            return None;
        }
        let n = dfo_rulesc::net::sea::season::sea_season_of_day(Some(&Value::from(day)));
        match self.ether.season {
            Some([k, ..]) if n < k => return None,
            Some([k, ..]) if n == k => {}
            _ => self.ether.season = Some([n, 0.0, 0.0]),
        }
        self.ether.season.as_mut()
    }
    /// The deepest an Eltheric voyage has gone, and the season's deepest for world day `day`.
    pub fn deepest(&mut self, d: f64, day: f64) {
        if !d.is_finite() {
            return;
        }
        if d > self.log_n("deepest") {
            self.log["deepest"] = jnum(d.floor());
        }
        if let Some(s) = self.season_at(day) {
            s[1] = s[1].max(SEA_DEEPEST_MAX.min(d.floor()));
        }
    }
    /// The richest prize, kept while none richer is taken; `name` `None` is undefined.
    pub fn prize(&mut self, name: Option<&Value>, worth: f64) {
        let best = self.log.get("best").and_then(|b| b.get("worth")).and_then(Value::as_f64);
        if worth.is_finite() && worth > 0.0 && best.is_none_or(|b| worth > b) {
            let name = match name {
                None | Some(Value::Null) => "a prize".to_string(),
                Some(v) => js_string(v),
            };
            self.log["best"] = json!({ "name": slice16(&name, 48), "worth": worth.floor() });
        }
    }
    /// The rank changes since the last read, read once.
    pub fn take_rank_changes(&mut self) -> Vec<RankChange> {
        std::mem::take(&mut self.rank_changes)
    }

    // ── the letter of marque ──
    /// The letter held while `now` is before its end.
    pub fn marque(&self, now: f64) -> Option<(String, f64)> {
        self.marque.clone().filter(|(_, until)| now.is_finite() && now < *until)
    }
    pub fn set_marque(&mut self, crown: &Value, until: f64) {
        if let (Some(i), true) = (crown_index(Some(crown)), until.is_finite()) {
            self.marque = Some((CROWNS[i].0.into(), until.floor()));
        }
    }
    pub fn tear_marque(&mut self) -> Option<(String, f64)> {
        self.marque.take()
    }

    // ── the contracts ──
    pub fn contracts(&self) -> Vec<Value> {
        self.contracts.iter().map(|(_, c)| c.clone()).collect()
    }
    pub fn taken(&self) -> Vec<Value> {
        self.taken.clone()
    }
    /// A contract taken on: refused past CONTRACTS_MAX, or one held already.
    pub fn hold_contract(&mut self, c: &Value) -> bool {
        if !truthy(Some(c))
            || self.contracts.len() >= CONTRACTS_MAX
            || self.contracts.iter().any(|(_, x)| strict(x.get("id"), c.get("id")))
        {
            return false;
        }
        self.serial += 1;
        self.contracts.push((self.serial, c.clone()));
        // `taken.push(c.id)`: an id that is none writes as null
        self.taken.push(c.get("id").cloned().unwrap_or(Value::Null));
        self.taken = last_n(std::mem::take(&mut self.taken), BOARD_TAKEN_MAX);
        true
    }
    fn finish(&mut self, serial: u64, ok: bool) {
        let Some(at) = self.contracts.iter().position(|(s, _)| *s == serial) else { return };
        let (_, c) = self.contracts.remove(at);
        let crown = c.get("crown").cloned().unwrap_or(Value::Null);
        if !ok {
            self.regard(&crown, STANDING_FAILED);
            return;
        }
        self.regard(&crown, fin(c.get("standing")).unwrap_or(f64::NAN));
        self.note(c.get("kind").unwrap_or(&Value::Null), None);
        let pay = c.get("pay").map(|p| p.as_f64().unwrap_or(f64::NAN));
        self.note(&Value::from("earned"), pay);
    }
    /// What happened at sea, to the contracts held (`contractEvent`).
    pub fn contract_event(&mut self, ev: &Value) -> ContractMoves {
        let mut out = ContractMoves::default();
        let ty = ev.get("type").and_then(Value::as_str);
        let one = matches!(ty, Some("end" | "study" | "haul"));
        let mut order: Vec<(u64, Value)> = self.contracts.clone();
        if one {
            let own = |c: &Value| {
                f64::from(u8::from(
                    c.get("kind").and_then(Value::as_str) == Some("bounty") && strict(c.get("id"), ev.get("bounty")),
                ))
            };
            sort_by(&mut order, |(_, a), (_, b)| {
                let d = own(b) - own(a);
                if d != 0.0 {
                    d
                } else {
                    to_number(a.get("until")) - to_number(b.get("until"))
                }
            });
        }
        for (serial, _) in order.iter().map(|(s, c)| (*s, c)) {
            let Some(at) = self.contracts.iter().position(|(s, _)| *s == serial) else { continue };
            let c = &mut self.contracts[at].1;
            if c.get("task") == Some(&Value::Bool(true)) && ty != Some("settled") && ty != Some("lost") {
                continue;
            }
            let was = int32(c.get("done"));
            let r = advance(c, ev);
            let now_done = int32(c.get("done"));
            let snap = c.clone();
            match r {
                Some("done") => {
                    self.finish(serial, true);
                    out.done.push(snap);
                }
                Some("failed") => {
                    self.finish(serial, false);
                    out.failed.push(snap);
                }
                Some(_) => {
                    self.contracts.remove(at);
                    out.voided.push(snap);
                }
                None if now_done != was => out.moved.push(snap),
                None => {}
            }
            if one && (r.is_some() || now_done != was) {
                break;
            }
        }
        out
    }
    /// Every contract whose term is out at `now` failed and off the list.
    pub fn expire_contracts(&mut self, now: f64) -> Vec<Value> {
        let failed: Vec<(u64, Value)> = self.contracts.iter().filter(|(_, c)| expired(c, now)).cloned().collect();
        for (s, _) in &failed {
            self.finish(*s, false);
        }
        failed.into_iter().map(|(_, c)| c).collect()
    }
    /// A contract given up: off the list, STANDING_ABANDONED with its crown.
    pub fn abandon_contract(&mut self, id: Option<&Value>) -> Option<Value> {
        let at = self.contracts.iter().position(|(_, x)| strict(x.get("id"), id))?;
        let (_, c) = self.contracts.remove(at);
        self.regard(c.get("crown").unwrap_or(&Value::Null), STANDING_ABANDONED);
        Some(c)
    }

    // ── the charts ──
    pub fn charts(&self) -> Vec<Value> {
        self.charts.clone()
    }
    /// A chart read, marked: never one twice, never past CHARTS_MAX.
    pub fn mark_chart(&mut self, c: &Value) -> bool {
        let Some(id) = c.get("id").filter(|v| v.is_string()) else { return false };
        if !truthy(Some(c))
            || self.charts.iter().any(|x| strict(x.get("id"), Some(id)))
            || self.charts.len() >= CHARTS_MAX
        {
            return false;
        }
        self.charts.push(c.clone());
        true
    }
    /// A chart's cache raised: off the charts, remembered raised, and the log's `maps`.
    pub fn raise_chart(&mut self, id: Option<&Value>) -> Option<Value> {
        let at = self.charts.iter().position(|x| strict(x.get("id"), id))?;
        let c = self.charts.remove(at);
        let id = c["id"].as_str().unwrap_or_default().to_string();
        self.raised.retain(|x| *x != id);
        self.raised.push(id);
        self.raised = last_n(std::mem::take(&mut self.raised), CHARTS_RAISED_KEEP);
        self.note(&Value::from("maps"), None);
        Some(c)
    }
    pub fn was_raised(&self, id: &Value) -> bool {
        id.as_str().is_some_and(|id| self.raised.iter().any(|x| x == id))
    }

    // ── the exchange's dealing ──
    /// The dealing at `port`'s exchange on `day`: `(bought, sold)`, none on another day.
    pub fn dealt_at(&self, port: &Value, day: f64) -> (JsMap<f64>, JsMap<f64>) {
        port.as_str().and_then(|p| self.dealt.as_ref().filter(|d| d.day == day)?.at.get(p).cloned()).unwrap_or_default()
    }
    /// `n` of good `id` bought from (`side` "bought") or sold to ("sold") `port`'s exchange on `day`.
    pub fn deal(&mut self, port: &Value, day: f64, id: &Value, n: f64, side: &Value) {
        let (Some(port), Some(side)) = (port.as_str(), side.as_str().filter(|s| *s == "bought" || *s == "sold")) else {
            return;
        };
        if self.dealt.as_ref().is_none_or(|d| d.day != day) {
            self.dealt = Some(Dealt { day, at: JsMap::default() });
        }
        let dealt = self.dealt.as_mut().expect("set above");
        if dealt.at.get(port).is_none() {
            if dealt.at.len() >= DEALT_PORTS_MAX {
                let first = dealt.at.list()[0].0.clone();
                dealt.at.remove(&first);
            }
            dealt.at.set(port, (JsMap::default(), JsMap::default()));
        }
        let mut at = dealt.at.get(port).cloned().expect("set above");
        let book = if side == "bought" { &mut at.0 } else { &mut at.1 };
        let key = js_string(id);
        let was = book.get(&key).map_or(0.0, |x| f64::from(to_int32(*x)));
        book.set(&key, was + f64::from(to_int32(n)).max(0.0));
        dealt.at.set(port, at);
    }

    // ── the Eltheric record ──
    /// An isle charted: the log's `islands` the first time. Answers whether it was new.
    pub fn chart_isle(&mut self, key: &Value) -> bool {
        let Some(k) = key.as_str() else { return false };
        if self.ether.charted_set.contains(k) || self.ether.charted.len() >= ETHER_CHARTED_MAX {
            return false;
        }
        self.ether.charted.push(k.into());
        self.ether.charted_set.insert(k.into());
        self.note(&Value::from("islands"), None);
        true
    }
    pub fn is_charted(&self, key: &Value) -> bool {
        key.as_str().is_some_and(|k| self.ether.charted_set.contains(k))
    }
    pub fn charted(&self) -> Vec<String> {
        self.ether.charted.clone()
    }
    pub fn charted_count(&self) -> usize {
        self.ether.charted.len()
    }
    /// A legend ended on `day`, one more in that day's season.
    pub fn end_legend(&mut self, id: &Value, day: f64) {
        let Some(id) = id.as_str() else { return };
        if !day.is_finite() {
            return;
        }
        self.ether.legends.set(id, day.floor());
        if let Some(s) = self.season_at(day) {
            s[2] = whole_f(s[2] + 1.0);
        }
    }
    pub fn legend_day(&self, id: &Value) -> Option<f64> {
        self.ether.legends.get(id.as_str()?).copied().filter(|d| d.is_finite())
    }
    /// A treasure fleet's sailing whose flagship the captain ended. Answers whether it was new.
    pub fn end_fleet(&mut self, n: f64) -> bool {
        if !(is_int(n) && n.abs() <= MAX_SAFE) || self.ether.fleets.contains(&n) {
            return false;
        }
        self.ether.fleets.push(n);
        self.ether.fleets = last_n(std::mem::take(&mut self.ether.fleets), ETHER_FLEETS_KEEP);
        true
    }
    pub fn fleet_ended(&self, n: f64) -> bool {
        self.ether.fleets.contains(&n)
    }
    /// A cask of a storm's wrack hauled. Answers whether it was new.
    pub fn haul_wrack(&mut self, id: &Value) -> bool {
        let Some(id) = id.as_str().filter(|s| len16(s) <= 48) else { return false };
        if self.ether.wrack.iter().any(|x| x == id) {
            return false;
        }
        self.ether.wrack.push(id.into());
        self.ether.wrack = last_n(std::mem::take(&mut self.ether.wrack), ETHER_WRACK_KEEP);
        true
    }
    pub fn wrack_hauled(&self, id: &Value) -> bool {
        id.as_str().is_some_and(|id| self.ether.wrack.iter().any(|x| x == id))
    }
    /// A wild isle's strand gathered on `day` (the newest ETHER_HARVEST_KEEP kept).
    pub fn gathered(&mut self, key: &Value, day: f64) {
        let Some(k) = key.as_str() else { return };
        if !day.is_finite() {
            return;
        }
        let h = &mut self.ether.harvested;
        h.remove(k);
        h.set(k, day.floor());
        let keys = h.list();
        for (k, _) in keys.iter().take(keys.len().saturating_sub(ETHER_HARVEST_KEEP)) {
            h.remove(k);
        }
    }
    pub fn gathered_day(&self, key: &Value) -> Option<f64> {
        self.ether.harvested.get(key.as_str()?).copied().filter(|d| d.is_finite())
    }
    /// The Bay's waters the last crossing out set sail from.
    pub fn set_crossed_from(&mut self, at: &Value) {
        self.ether.from = way_from(at);
    }
    pub fn crossed_from(&self) -> Option<(f64, f64)> {
        self.ether.from
    }
    pub fn crossed(&mut self) {
        self.ether.crossings = whole_f(self.ether.crossings + 1.0);
    }
    pub fn crossings(&self) -> f64 {
        self.ether.crossings
    }
    /// A legend heard of: her haunt on the captain's charts from now.
    pub fn hear_legend(&mut self, id: &Value) {
        if let Some(id) = id.as_str() {
            if !self.ether.heard.iter().any(|x| x == id) && self.ether.heard.len() < LOG_LIST_MAX {
                self.ether.heard.push(id.into());
            }
        }
    }
    pub fn heard(&self) -> Vec<String> {
        self.ether.heard.clone()
    }
    /// The season's figures kept: `[n, deepest, legends]`.
    pub fn season(&self) -> Option<[f64; 3]> {
        self.ether.season
    }

    // ── the captain's level and sky ──
    pub fn captain(&self) -> Captain {
        captain_of(&self.log)
    }
    pub fn tree(&self) -> Vec<&'static str> {
        self.tree.clone()
    }
    /// The sky set, through the law. Answers the stars held.
    pub fn set_tree(&mut self, ids: &Value) -> Vec<&'static str> {
        self.tree = held_stars(ids, captain_of(&self.log).points);
        self.stats = star_stats(&tree_json(&self.tree));
        self.tree.clone()
    }
    /// What the stars held do, by CAPTAIN_STATS' keys.
    pub fn stats(&self) -> Vec<(&'static str, f64)> {
        CAPTAIN_STATS.iter().copied().zip(self.stats).collect()
    }

    // ── the save ──
    /// A new save (`newSaveData`).
    pub fn new_save_data() -> Value {
        json!({
            "v": 1, "log": new_log(), "standing": { "Daggerfall": 0, "Wayrest": 0, "Sentinel": 0 }, "marque": null,
            "contracts": [], "taken": [], "dealt": null, "charts": [], "raised": [], "ether": new_ether(), "tree": ["helm"],
        })
    }
    /// The save (`getSaveData`), as JSON keeps it.
    pub fn get_save_data(&self) -> Value {
        let standing: Map<String, Value> =
            CROWNS.iter().zip(self.standing).map(|((c, _), s)| ((*c).into(), jnum(s))).collect();
        let dealt = self.dealt.as_ref().map_or(Value::Null, |d| {
            let at: Map<String, Value> =
                d.at.list()
                    .into_iter()
                    .map(|(p, (b, s))| (p, json!({ "bought": counts_json(&b), "sold": counts_json(&s) })))
                    .collect();
            json!({ "day": jnum(d.day), "at": at })
        });
        json!({
            "v": 1,
            "log": self.log,
            "standing": standing,
            "marque": self.marque.as_ref().map_or(Value::Null, |(c, u)| json!({ "crown": c, "until": jnum(*u) })),
            "contracts": self.contracts(),
            "taken": self.taken,
            "dealt": dealt,
            "charts": self.charts,
            "raised": self.raised,
            "ether": self.ether.json(),
            "tree": tree_json(&self.tree),
        })
    }
    /// The save read back (`restoreSaveData`): every field through its door, anything else none.
    pub fn restore_save_data(&mut self, r: &Value) {
        *self = Self::new();
        if !(r.is_object() || r.is_array()) {
            return;
        }
        let l = r.get("log").filter(|l| l.is_object() || l.is_array());
        let get = |k: &str| l.and_then(|l| l.get(k));
        for k in LOG_TRADES {
            self.log["sunk"][k] = jnum(whole(get("sunk").and_then(|s| s.get(k))));
            self.log["taken"][k] = jnum(whole(get("taken").and_then(|s| s.get(k))));
        }
        for k in LOG_CONTRACTS {
            self.log["contracts"][k] = jnum(whole(get("contracts").and_then(|s| s.get(k))));
        }
        for k in ["repelled", "claimed", "plunder", "earned", "traded", "maps", "islands", "deepest"] {
            self.log[k] = jnum(whole(get(k)));
        }
        let sailed = fin(get("sailed")).filter(|s| *s > 0.0).map_or(0.0, |s| s.min(SAILED_MAX_M));
        self.log["sailed"] = jnum(sailed);
        self.log["legends"] = Value::Array(last_n(
            get("legends")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|n| Value::from(slice16(n, 48)))
                .collect(),
            LOG_LIST_MAX,
        ));
        let best = get("best");
        self.log["best"] =
            match (best.and_then(|b| b.get("name")).and_then(Value::as_str), fin(best.and_then(|b| b.get("worth")))) {
                (Some(name), Some(w)) => json!({ "name": slice16(name, 48), "worth": whole_f(w) }),
                _ => Value::Null,
            };
        self.log["departed"] = get("departed").and_then(|d| restore_departed(d, sailed)).unwrap_or(Value::Null);
        for (i, (c, _)) in CROWNS.iter().enumerate() {
            let v = to_number(r.get("standing").and_then(|s| s.get(*c)));
            self.standing[i] = if v.is_finite() { round(v).clamp(CROWN_STANDING_MIN, CROWN_STANDING_MAX) } else { 0.0 };
        }
        if let Some(m) = r.get("marque").filter(|m| truthy(Some(m))) {
            if let (Some(i), Some(u)) = (crown_index(m.get("crown")), fin(m.get("until"))) {
                self.marque = Some((CROWNS[i].0.into(), u.min(MARQUE_UNTIL_MAX).floor()));
            }
        }
        let list = |k: &str| r.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
        let once = |v: Vec<Value>| {
            let mut out: Vec<Value> = Vec::new();
            for c in v {
                if !out.iter().any(|x| strict(x.get("id"), c.get("id"))) {
                    out.push(c);
                }
            }
            out
        };
        let contracts: Vec<Value> = list("contracts")
            .iter()
            .filter_map(restore_contract)
            .filter(|c| crown_index(c.get("crown")).is_some())
            .collect();
        for c in once(contracts).into_iter().take(CONTRACTS_MAX) {
            self.serial += 1;
            self.contracts.push((self.serial, c));
        }
        self.taken = last_n(list("taken").into_iter().filter(Value::is_string).collect(), BOARD_TAKEN_MAX);
        let counts = |o: Option<&Value>| {
            let mut m = JsMap::default();
            for (k, n) in entries(o.filter(|o| o.is_object() || o.is_array())) {
                if let Some(n) = fin(Some(n)).filter(|n| *n > 0.0) {
                    m.set(&k, n.floor());
                }
            }
            m
        };
        if let Some(d) = r.get("dealt") {
            let at = d.get("at").filter(|a| a.is_object() || a.is_array());
            if let (Some(day), Some(at)) = (fin(d.get("day")), at) {
                let mut m = JsMap::default();
                let all = entries(Some(at));
                for (port, x) in last_n(all, DEALT_PORTS_MAX) {
                    m.set(&port, (counts(x.get("bought")), counts(x.get("sold"))));
                }
                self.dealt = Some(Dealt { day: day.floor(), at: m });
            } else if let (Some(port), Some(day)) = (d.get("port").and_then(Value::as_str), fin(d.get("day"))) {
                let mut m = JsMap::default();
                m.set(port, (counts(d.get("bought")), counts(d.get("sold"))));
                self.dealt = Some(Dealt { day: day.floor(), at: m });
            }
        }
        let charts: Vec<Value> = list("charts")
            .iter()
            .filter(|c| {
                c.get("id").is_some_and(Value::is_string)
                    && fin(c.get("px")).is_some()
                    && fin(c.get("py")).is_some()
                    && fin(c.get("seed")).is_some()
            })
            .map(|c| {
                let s = |k: &str| c.get(k).filter(|v| !v.is_null()).map_or(String::new(), js_string);
                json!({
                    "id": c["id"],
                    "seed": to_uint32(c["seed"].as_f64().unwrap_or(0.0)),
                    "px": c["px"].as_f64().unwrap_or(0.0).floor(),
                    "py": c["py"].as_f64().unwrap_or(0.0).floor(),
                    "near": s("near"),
                    "words": s("words"),
                })
            })
            .collect();
        self.charts = once(charts).into_iter().take(CHARTS_MAX).collect();
        let strings = |v: Option<&Value>, most: usize| -> Vec<String> {
            uniq(
                v.and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .filter(|s| len16(s) <= most)
                    .map(String::from)
                    .collect(),
            )
        };
        self.raised = last_n(strings(r.get("raised"), 64), CHARTS_RAISED_KEEP);
        let e = r.get("ether").filter(|e| e.is_object() || e.is_array());
        let eg = |k: &str| e.and_then(|e| e.get(k));
        let isle = |s: &str| {
            let ok = |p: &str| (1..=4).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit());
            s.split_once(',').is_some_and(|(a, b)| ok(a) && ok(b))
        };
        let charted: Vec<String> = strings(eg("charted"), usize::MAX).into_iter().filter(|s| isle(s)).collect();
        self.ether.charted = charted.into_iter().take(ETHER_CHARTED_MAX).collect();
        self.ether.charted_set = self.ether.charted.iter().cloned().collect();
        let days = |o: Option<&Value>, keep: usize| {
            let kept: Vec<(String, f64)> = entries(o.filter(|o| o.is_object() || o.is_array()))
                .into_iter()
                .filter_map(|(k, d)| Some((k, fin(Some(d))?.floor())))
                .collect();
            let mut m = JsMap::default();
            for (k, d) in last_n(kept, keep) {
                m.set(&k, d);
            }
            m
        };
        self.ether.legends = days(eg("legends"), LOG_LIST_MAX);
        self.ether.harvested = days(eg("harvested"), ETHER_HARVEST_KEEP);
        self.ether.from = eg("from").and_then(way_from);
        self.ether.crossings = whole(eg("crossings"));
        self.ether.heard = strings(eg("heard"), 24).into_iter().take(LOG_LIST_MAX).collect();
        self.ether.season = eg("season").and_then(restore_season).map(|s| {
            [s["n"].as_f64().unwrap_or(0.0), s["deepest"].as_f64().unwrap_or(0.0), s["legends"].as_f64().unwrap_or(0.0)]
        });
        let fleets: Vec<f64> = eg("fleets")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|n| fin(Some(n)))
            .filter(|n| is_int(*n) && n.abs() <= MAX_SAFE && *n >= 0.0)
            .collect();
        self.ether.fleets = last_n(uniq(fleets), ETHER_FLEETS_KEEP);
        self.ether.wrack = last_n(strings(eg("wrack"), 48), ETHER_WRACK_KEEP);
        self.tree = held_stars(r.get("tree").unwrap_or(&Value::Null), captain_of(&self.log).points);
        self.stats = star_stats(&tree_json(&self.tree));
    }
}

/// `wayOutOf(at)` read off a JSON value (`at && ...`).
fn way_from(at: &Value) -> Option<(f64, f64)> {
    if !truthy(Some(at)) {
        return None;
    }
    way_out_of(fin(at.get("px")).unwrap_or(f64::NAN), fin(at.get("py")).unwrap_or(f64::NAN))
}
