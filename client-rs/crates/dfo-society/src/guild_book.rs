//! The Guild tab's book of the character's player guild (`src/net/guild/guildBook.js` `GuildBook`): what the account
//! service last said of the guild, the invitations and requests, the shop and the vault, and the acts the tab sends.
//! The service decides every guild act; the client checks a button's terms first and keeps the purse in step.
//!
//! The JS awaits the service through a door; here the caller sends each [`DoorCall`] and hands the answer back.
//! An act runs: [`GuildBook::act_start`], the act's own calls (built by the `*_call` functions, with their checks
//! before and after), [`GuildBook::act_answer`], then a look ([`GuildBook::look_start`], [`GuildBook::look_end`]),
//! then [`GuildBook::act_done`].
//!
//! The client decides here, offline of the service: the founding's purse check and pay (and the disband when the
//! purse cannot pay), a deposit's purse taken first and given back on a refusal, and a withdrawal's coin or letter.

use crate::guild_arms::{heraldry_of, ArmsBook};
use crate::guild_law::{guild_gold_ok, GUILD_FOUND_GOLD};
use crate::guild_stock::GuildStock;
use crate::social::last_online_text;
use dfo_sheet::js::{is_safe_integer, number_to_string};
use dfo_sheet::jsval::{value_to_js_string, JsNum};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

/// How long a shop read that failed waits before another, and how long a look stays fresh, in ms.
pub const GUILD_SHOP_RETRY_MS: f64 = 30_000.0;
pub const GUILD_FRESH_MS: f64 = 30_000.0;
/// A member is online within this many seconds of their last beat (`PLAY_GRACE_S`).
pub const PLAY_GRACE_S: f64 = 600.0;
/// What the tab says when a deposit's answer was lost.
pub const GUILD_DEPOSIT_UNSURE: &str =
    "No reply came back. Check the ledger before you deposit again: the gold may already be in the treasury.";
/// A hall's entries (`GUILD_HALL_ENTRIES`, `src/net/hallLaw.js`).
pub const GUILD_HALL_ENTRIES: [&str; 2] = ["guild", "public"];

/// The service's refusals: the act did not land, so a purse taken for it is given back.
pub const REFUSED: [&str; 16] = [
    "no-session",
    "guilds-need-account",
    "guild-character",
    "bad-gold",
    "guild-rank",
    "guild-rate",
    "no-guild",
    "guild-treasury-full",
    "auth",
    "rate",
    "body",
    "too-large",
    "method",
    "not-found",
    "no-database",
    "no-player",
];
const HERALDRY_REFUSED: [&str; 6] =
    ["bad-heraldry", "heraldry-same", "heraldry-moved", "heraldry-drakes", "marks-closed", "marks-rid"];
const LOST: [&str; 3] = ["offline", "server", "timeout"];

/// `guildRefused(error)`.
pub fn guild_refused(error: Option<&str>) -> bool {
    error.is_some_and(|e| REFUSED.contains(&e))
}

/// JS truthiness of a value (absent is falsy).
pub fn truthy(v: Option<&Value>) -> bool {
    v.is_some_and(|v| JsNum::from_value(v).truthy())
}

/// `String(v)` (absent is "undefined").
fn js_str(v: Option<&Value>) -> String {
    v.map_or_else(|| "undefined".to_string(), value_to_js_string)
}

/// `${v ?? ""}`.
fn or_empty(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(v) => value_to_js_string(v),
    }
}

fn str_of(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

/// `guildMemberOnline(m, nowMs)`: none where the member was never seen.
pub fn guild_member_online(m: &Value, now_ms: f64) -> Option<bool> {
    let seen = m.get("seenAt").and_then(Value::as_f64).filter(|s| is_safe_integer(*s))?;
    let you = m.get("you") == Some(&Value::Bool(true)) && m.get("hidden") != Some(&Value::Bool(true));
    Some(you || now_ms - seen * 1e3 <= PLAY_GRACE_S * 1e3)
}

/// `guildSeenText(m, nowMs)`.
pub fn guild_seen_text(m: &Value, now_ms: f64) -> String {
    match guild_member_online(m, now_ms) {
        None => String::new(),
        Some(online) => last_online_text(online, m.get("seenAt").and_then(Value::as_f64).map(|s| s * 1e3), now_ms),
    }
}

/// `pictureKey(s)`: a short key of a long string (its UTF-16 length and FNV-1a).
pub fn picture_key(s: &str) -> String {
    let mut h: u32 = 2_166_136_261;
    let mut len = 0usize;
    for u in s.encode_utf16() {
        h = (h ^ u32::from(u)).wrapping_mul(16_777_619);
        len += 1;
    }
    format!("{len}:{}", radix36(u64::from(h)))
}

fn radix36(mut n: u64) -> String {
    if n == 0 {
        return "0".into();
    }
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    while n > 0 {
        out.push(digits[(n % 36) as usize]);
        n /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// `guildBadgeKey(guild)`: the guild, its tag and the member who is me, as one key.
pub fn guild_badge_key(guild: &Value) -> String {
    if !guild.is_object() && !guild.is_array() {
        return String::new();
    }
    let you = match guild.get("members") {
        Some(Value::Array(ms)) => {
            ms.iter().find(|m| truthy(m.get("you"))).map_or(String::new(), |m| or_empty(m.get("member")))
        }
        _ => String::new(),
    };
    format!("{}|{}|{}", or_empty(guild.get("id")), or_empty(guild.get("tag")), you)
}

/// `JSON.stringify(v)` as V8 writes it: numbers as JS prints them, objects in their key order.
fn js_json(v: &Value) -> String {
    match v {
        Value::Number(n) => n.as_f64().map_or_else(|| n.to_string(), number_to_string),
        Value::Array(a) => format!("[{}]", a.iter().map(js_json).collect::<Vec<_>>().join(",")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter().map(|(k, v)| format!("{}:{}", Value::String(k.clone()), js_json(v))).collect::<Vec<_>>().join(",")
        ),
        other => other.to_string(),
    }
}

/// `{ ...m, seenAt: undefined }`: a member as the picture reads it.
fn unseen(m: &Value) -> Value {
    match m {
        Value::Object(o) => {
            let mut o = o.clone();
            o.remove("seenAt");
            Value::Object(o)
        }
        Value::Array(a) => Value::Object(a.iter().enumerate().map(|(i, v)| (i.to_string(), v.clone())).collect()),
        Value::String(s) => {
            Value::Object(s.chars().enumerate().map(|(i, c)| (i.to_string(), Value::String(c.to_string()))).collect())
        }
        _ => Value::Object(Map::new()),
    }
}

/// `pictureOf(state, guild, invites)`: what the tab shows, as one string, a member's last beat left out.
fn picture_of(state: &str, guild: &Value, invites: &[Value], requests: &[Value]) -> String {
    let g = match guild.get("members") {
        Some(Value::Array(ms)) => {
            let mut g = guild.clone();
            if let Some(o) = g.as_object_mut() {
                o.insert("members".into(), Value::Array(ms.iter().map(unseen).collect()));
            }
            g
        }
        _ => guild.clone(),
    };
    js_json(&json!([state, g, [invites, requests]]))
}

/// One call the book makes of the service's door: the door's method and its arguments.
#[derive(Clone, Debug, PartialEq)]
pub struct DoorCall {
    pub method: &'static str,
    pub args: Vec<Value>,
}

fn call(method: &'static str, args: Vec<Value>) -> DoorCall {
    DoorCall { method, args }
}

/// What a look found beyond the book: an order for the rooms, and whether the character's rank or hall moved.
#[derive(Clone, Debug, PartialEq)]
pub struct LookEnd {
    pub answer: Value,
    /// `onOrders({ order })`.
    pub order: Option<String>,
    /// `onRank()`: the town is read again.
    pub rank_moved: bool,
}

/// What a founding does after the service's answer, where the purse pays after (not a realm character).
#[derive(Clone, Debug, PartialEq)]
pub enum FoundNext {
    /// The act's answer as it stands.
    Answer(Value),
    /// The purse can no longer pay: send `disband` (its `outOrder` to the rooms), then answer `{ ok: false, error:
    /// 'gold' }`.
    Disband(DoorCall),
    /// Pay `GUILD_FOUND_GOLD` from the purse, then answer the service's answer.
    Pay(Value),
}

/// The book.
#[derive(Clone, Debug, PartialEq)]
pub struct GuildBook {
    /// "unknown", "ready", "error", "signed-out" or "guest".
    pub state: String,
    pub error: Option<String>,
    /// The character's guild as the service said it, `null` for none.
    pub guild: Value,
    pub invites: Vec<Value>,
    pub requests: Vec<Value>,
    pub version: u64,
    /// When the last look started or ended, ms.
    pub at: f64,
    pub busy: bool,
    /// A look is under way.
    pub looking: bool,
    carried: Option<String>,
    ranked: String,
    heraldry_ask: Option<(String, String)>,
    castle_ask: Option<(String, String)>,
    asks: BTreeMap<String, (String, String)>,
    pub shop_view: Value,
    pub shop_error: Option<String>,
    shop_tag: Option<Value>,
    shop_gen: u64,
    stock_fail_at: f64,
    stock_asked: bool,
    pub vault_view: Value,
    pub vault_error: Option<String>,
    vault_for: Option<String>,
    vault_gen: u64,
}

impl Default for GuildBook {
    fn default() -> Self {
        GuildBook {
            state: "unknown".into(),
            error: None,
            guild: Value::Null,
            invites: Vec::new(),
            requests: Vec::new(),
            version: 0,
            at: 0.0,
            busy: false,
            looking: false,
            carried: None,
            ranked: String::new(),
            heraldry_ask: None,
            castle_ask: None,
            asks: BTreeMap::new(),
            shop_view: Value::Null,
            shop_error: None,
            shop_tag: None,
            shop_gen: 0,
            stock_fail_at: f64::NEG_INFINITY,
            stock_asked: false,
            vault_view: Value::Null,
            vault_error: None,
            vault_for: None,
            vault_gen: 0,
        }
    }
}

fn fail(error: &str) -> Value {
    json!({ "ok": false, "error": error })
}

fn guild_id_or_empty(guild: &Value) -> String {
    or_empty(guild.get("id"))
}

impl GuildBook {
    fn changed(&mut self) {
        self.version += 1;
    }

    /// `_whole(error)`: no session or a guest answers for the whole tab; true when it was one.
    pub fn whole(&mut self, error: Option<&str>) -> bool {
        let state = match error {
            Some("no-session") | Some("auth") => "signed-out",
            Some("guilds-need-account") => "guest",
            _ => return false,
        };
        self.state = state.into();
        self.guild = Value::Null;
        self.invites.clear();
        self.requests.clear();
        self.error = error.map(str::to_string);
        self.changed();
        true
    }

    /// `stale(nowMs)`: a look is due.
    pub fn stale(&self, now_ms: f64) -> bool {
        !self.looking && (self.at == 0.0 || now_ms - self.at >= GUILD_FRESH_MS)
    }

    /// The start of a look (`refresh`): `Ok(calls)` to send (the character's guild, then the account's invitations;
    /// the Marks book refreshes beside them), or `Err(answer)` at once for no character. A look under way answers
    /// `Ok(vec![])`: the caller waits for that one.
    pub fn look_start(&mut self, now: f64, character: Option<&str>) -> Result<Vec<DoorCall>, Value> {
        if self.looking {
            return Ok(Vec::new());
        }
        self.at = now;
        let Some(c) = character else {
            self.state = "error".into();
            self.error = Some("guild-character".into());
            self.changed();
            return Err(fail("guild-character"));
        };
        self.looking = true;
        Ok(vec![call("mine", vec![json!(c)]), call("invites", vec![])])
    }

    /// The end of a look: the two answers (`mine`, `invites`) taken in.
    pub fn look_end(
        &mut self,
        now: f64,
        mine: &Value,
        inv: &Value,
        arms: &mut ArmsBook,
        stock: &mut GuildStock,
    ) -> LookEnd {
        self.looking = false;
        self.at = now;
        let none = |answer| LookEnd { answer, order: None, rank_moved: false };
        for r in [mine, inv] {
            if !truthy(r.get("ok")) && self.whole(str_of(r.get("error"))) {
                return none(json!({ "ok": false, "error": r.get("error").cloned().unwrap_or(Value::Null) }));
            }
        }
        if !truthy(mine.get("ok")) || !truthy(inv.get("ok")) {
            let bad = if !truthy(mine.get("ok")) { mine } else { inv };
            let error = match bad.get("error") {
                None | Some(Value::Null) => "server".to_string(),
                Some(e) => value_to_js_string(e),
            };
            self.state = "error".into();
            self.error = Some(error.clone());
            self.changed();
            return none(json!({ "ok": false, "error": error }));
        }
        let was = picture_of(&self.state, &self.guild, &self.invites, &self.requests);
        self.guild =
            mine.get("data").and_then(|d| d.get("guild")).filter(|g| !g.is_null()).cloned().unwrap_or(Value::Null);
        let g = self.guild.clone();
        let has = truthy(Some(&g));
        if has {
            if let Some(tag) = str_of(g.get("tag")) {
                arms.note(tag, g.get("heraldry"), g.get("logo"), g.get("name"), now);
            }
        }
        arms.note_own(str_of(g.get("tag")));
        let id = g.get("id").filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null);
        if self.shop_tag.as_ref() != Some(&id) {
            self.shop_tag = Some(id);
            self.shop_view = Value::Null;
            self.shop_error = None;
            self.shop_gen += 1;
            self.stock_fail_at = f64::NEG_INFINITY;
            stock.note_shop(None, false);
        }
        let list = |k: &str| match inv.get("data").and_then(|d| d.get(k)) {
            Some(Value::Array(a)) => a.clone(),
            _ => Vec::new(),
        };
        self.invites = list("invites");
        self.requests = list("requests");
        self.state = "ready".into();
        self.error = None;
        if picture_of(&self.state, &self.guild, &self.invites, &self.requests) != was {
            self.changed();
        }
        let key = guild_badge_key(&self.guild);
        let mut order = None;
        if let Some(o) = str_of(mine.get("data").and_then(|d| d.get("order"))) {
            if self.carried.as_deref() != Some(key.as_str()) {
                self.carried = Some(key);
                order = Some(o.to_string());
            }
        }
        let ranked = if has {
            format!("{}|{}|{}", js_str(g.get("id")), js_str(g.get("rank")), if truthy(g.get("hall")) { 1 } else { 0 })
        } else {
            String::new()
        };
        let rank_moved = ranked != self.ranked;
        self.ranked = ranked;
        LookEnd { answer: json!({ "ok": true }), order, rank_moved }
    }

    /// The start of an act (`_act`): the character, or the answer for none. The tab shows busy.
    pub fn act_start(&mut self, character: Option<&str>) -> Result<String, Value> {
        let c = character.ok_or_else(|| fail("guild-character"))?;
        self.busy = true;
        self.changed();
        Ok(c.to_string())
    }

    /// The act's own answer: what the tab is answered, and an `outOrder` for the rooms. The caller then looks, then
    /// calls [`GuildBook::act_done`].
    pub fn act_answer(&mut self, r: &Value) -> (Value, Option<String>) {
        let ok = truthy(r.get("ok"));
        if !ok {
            self.whole(str_of(r.get("error")));
        }
        let out_order =
            if ok { str_of(r.get("data").and_then(|d| d.get("outOrder"))).map(str::to_string) } else { None };
        let answer = if ok {
            // the JS's `data: undefined` leaves the key out
            match r.get("data") {
                Some(d) => json!({ "ok": true, "data": d }),
                None => json!({ "ok": true }),
            }
        } else {
            let mut o = Map::new();
            o.insert("ok".into(), false.into());
            let error = r.get("error").filter(|e| !e.is_null()).cloned().unwrap_or_else(|| json!("server"));
            o.insert("error".into(), error);
            if let Some(why) = r.get("why").filter(|w| w.is_string()) {
                o.insert("why".into(), why.clone());
            }
            if let Some(at) = r.get("at").filter(|a| a.as_f64().is_some_and(is_safe_integer)) {
                o.insert("at".into(), at.clone());
            }
            if let Some(keeps) = r.get("keeps").filter(|k| k.is_array()) {
                o.insert("keeps".into(), keeps.clone());
            }
            Value::Object(o)
        };
        self.busy = false;
        (answer, out_order)
    }

    /// The act's look is done.
    pub fn act_done(&mut self) {
        self.changed();
    }

    /// `found(name, tag)`'s check: the purse holds the founding's gold.
    pub fn found_check(wallet_gold: f64) -> Result<(), Value> {
        if wallet_gold < GUILD_FOUND_GOLD as f64 {
            Err(fail("gold"))
        } else {
            Ok(())
        }
    }

    /// The founding's call; `realm` is a realm character's record (`at`) and region, which pays in the same batch.
    pub fn found_call(character: &str, name: &Value, tag: &Value, realm: Option<(Value, Value)>) -> DoorCall {
        let mut o = Map::new();
        o.insert("character".into(), json!(character));
        o.insert("name".into(), name.clone());
        o.insert("tag".into(), tag.clone());
        if let Some((at, region)) = realm {
            o.insert("realm".into(), at);
            o.insert("region".into(), region);
        }
        call("found", vec![Value::Object(o)])
    }

    /// A founding's answer where the purse pays after: `gold` is the purse now.
    pub fn found_after(character: &str, r: &Value, gold: f64) -> FoundNext {
        if !truthy(r.get("ok")) {
            return FoundNext::Answer(r.clone());
        }
        if gold < GUILD_FOUND_GOLD as f64 {
            return FoundNext::Disband(call("disband", vec![json!(character)]));
        }
        FoundNext::Pay(r.clone())
    }

    /// `deposit(gold)`'s check: a movement the law allows, and the purse holds it.
    pub fn deposit_check(gold: &Value, wallet_gold: f64) -> Result<(), Value> {
        if !guild_gold_ok(gold) {
            return Err(fail("bad-gold"));
        }
        if wallet_gold < gold.as_f64().unwrap_or(f64::NAN) {
            return Err(fail("gold"));
        }
        Ok(())
    }

    /// A deposit's answer where the purse paid first: the answer, and whether the purse is given back.
    pub fn deposit_after(r: &Value) -> (Value, bool) {
        if truthy(r.get("ok")) {
            return (r.clone(), false);
        }
        if guild_refused(str_of(r.get("error"))) {
            return (r.clone(), true);
        }
        (fail("guild-unsure"), false)
    }

    /// `withdraw(gold)`'s check.
    pub fn withdraw_check(gold: &Value) -> Result<(), Value> {
        if guild_gold_ok(gold) {
            Ok(())
        } else {
            Err(fail("bad-gold"))
        }
    }

    /// A withdrawal's answer to the tab: `letter` (the purse could not carry it) said on a landed one.
    pub fn withdraw_said(answer: Value, letter: bool) -> Value {
        if truthy(answer.get("ok")) && letter {
            let mut a = answer;
            if let Some(o) = a.as_object_mut() {
                o.insert("letter".into(), true.into());
            }
            return a;
        }
        answer
    }

    /// `moveMarks`' answer from the Marks book.
    pub fn marks_answer(r: &Value) -> Value {
        if truthy(r.get("ok")) {
            json!({ "ok": true, "data": r })
        } else {
            json!({ "ok": false, "error": r.get("error").cloned().unwrap_or(Value::Null) })
        }
    }

    /// The request id a silver act carries (`_silver`): the same while the same thing is asked.
    pub fn silver_rid(&mut self, kind: &str, key: &str, mint: &mut dyn FnMut() -> String) -> String {
        if self.asks.get(kind).map(|(k, _)| k.as_str()) != Some(key) {
            self.asks.insert(kind.to_string(), (key.to_string(), mint()));
        }
        self.asks.get(kind).map(|(_, r)| r.clone()).unwrap_or_default()
    }

    /// A silver act's answer: anything but a lost answer lets its request id go.
    pub fn silver_after(&mut self, kind: &str, rid: &str, r: &Value) {
        let lost = !truthy(r.get("ok")) && str_of(r.get("error")).is_some_and(|e| LOST.contains(&e));
        if !lost && self.asks.get(kind).map(|(_, r)| r.as_str()) == Some(rid) {
            self.asks.remove(kind);
        }
    }

    /// `rename(name, tag)`'s silver key.
    pub fn rename_key(&self, name: Option<&Value>, tag: Option<&Value>) -> String {
        format!("{}|{}|{}", guild_id_or_empty(&self.guild), or_empty(name), or_empty(tag))
    }

    /// `buyWare(ware)`'s silver kind and key.
    pub fn ware_key(&self, ware: &str) -> (String, String) {
        let owned = match self.shop_view.get("wares") {
            Some(Value::Array(ws)) => ws
                .iter()
                .find(|w| w.get("key").and_then(Value::as_str) == Some(ware))
                .and_then(|w| w.get("owned"))
                .filter(|o| !o.is_null())
                .map_or_else(|| "0".to_string(), value_to_js_string),
            _ => "0".to_string(),
        };
        (format!("ware:{ware}"), format!("{}|{ware}|{owned}", guild_id_or_empty(&self.guild)))
    }

    /// `submitLogo(image)`'s silver key.
    pub fn logo_key(&self, image: &str) -> String {
        format!("{}|{}", guild_id_or_empty(&self.guild), picture_key(image))
    }

    /// The start of a shop read: its generation, or the answer for no character or no shop door.
    pub fn shop_start(&mut self, character: Option<&str>, has_door: bool) -> Result<(u64, DoorCall), Value> {
        let c = character.filter(|_| has_door).ok_or_else(|| fail("guild-character"))?;
        self.shop_gen += 1;
        Ok((self.shop_gen, call("shop", vec![json!(c)])))
    }

    /// A shop read's answer; only the latest read asked is kept.
    pub fn shop_end(&mut self, gen: u64, r: &Value, stock: &mut GuildStock) {
        if gen != self.shop_gen {
            return;
        }
        if truthy(r.get("ok")) {
            self.shop_view =
                r.get("data").and_then(|d| d.get("shop")).filter(|s| !s.is_null()).cloned().unwrap_or(Value::Null);
            self.shop_error = None;
            stock.note_shop(Some(&self.shop_view), false);
        } else {
            let error = str_of(r.get("error"));
            self.shop_error = Some(r.get("error").filter(|e| !e.is_null()).map_or("server".into(), value_to_js_string));
            self.whole(error);
            if matches!(error, Some("no-guild") | Some("guilds-need-account")) {
                stock.note_shop(None, true);
            }
        }
        self.changed();
    }

    /// A ware bought: true where its answer carried the shop (kept); false where the shop must be read again.
    pub fn ware_bought(&mut self, r: &Value, stock: &mut GuildStock) -> bool {
        let shop = r.get("data").and_then(|d| d.get("shop")).filter(|s| truthy(Some(s)));
        match shop {
            Some(s) if truthy(r.get("ok")) => {
                self.shop_gen += 1;
                self.shop_view = s.clone();
                self.shop_error = None;
                stock.note_shop(Some(s), false);
                self.changed();
                true
            }
            _ => false,
        }
    }

    /// The stock's reader (`setGuildStockReader`): whether to read the shop now; then [`GuildBook::stock_read`].
    pub fn stock_wanted(&mut self, now: f64) -> bool {
        if self.stock_asked || now - self.stock_fail_at < GUILD_SHOP_RETRY_MS {
            return false;
        }
        self.stock_asked = true;
        true
    }

    /// The stock's shop read ended: `ok` its answer's, false for a thrown one.
    pub fn stock_read(&mut self, now: f64, ok: bool) {
        self.stock_fail_at = if ok { f64::NEG_INFINITY } else { now };
        self.stock_asked = false;
    }

    fn whose(&self, character: Option<&str>) -> String {
        format!("{}|{}", character.unwrap_or("null"), guild_id_or_empty(&self.guild))
    }

    /// The start of a vault read: its generation and whose read it is.
    pub fn vault_start(&mut self, character: Option<&str>) -> Result<(u64, String, DoorCall), Value> {
        let c = character.ok_or_else(|| fail("guild-character"))?;
        let whose = self.whose(Some(c));
        if self.vault_for.as_deref() != Some(whose.as_str()) {
            self.vault_view = Value::Null;
            self.vault_error = None;
            self.vault_for = Some(whose.clone());
        }
        self.vault_gen += 1;
        Ok((self.vault_gen, whose, call("vault", vec![json!(c)])))
    }

    /// A vault read's answer, kept only while it is the latest and still the character's and guild's.
    pub fn vault_end(&mut self, gen: u64, whose: &str, character_now: Option<&str>, r: &Value) {
        if gen != self.vault_gen || whose != self.whose(character_now) {
            return;
        }
        if truthy(r.get("ok")) {
            self.vault_view =
                r.get("data").and_then(|d| d.get("vault")).filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null);
            self.vault_error = None;
        } else {
            self.vault_view = Value::Null;
            self.vault_error =
                Some(r.get("error").filter(|e| !e.is_null()).map_or("server".into(), value_to_js_string));
            self.whole(str_of(r.get("error")));
        }
        self.changed();
    }

    /// `vaultNow()`: the vault this book may show.
    pub fn vault_now(&self, character: Option<&str>) -> Option<&Value> {
        (self.vault_for.as_deref() == Some(self.whose(character).as_str())).then_some(&self.vault_view)
    }

    /// `vaultPut(item, count)`'s checks: a realm character with a pack, a piece the pack holds and the vault takes,
    /// and a count of its stack. Answers the count to put. `pick` is the item's place in the pack.
    pub fn vault_put_check(
        realm: bool,
        pick: Option<usize>,
        stack_count: Option<&Value>,
        count: Option<&Value>,
        refused: bool,
    ) -> Result<f64, Value> {
        if !realm {
            return Err(fail("realm-only"));
        }
        let stack = stack_count.and_then(Value::as_f64).filter(|s| is_safe_integer(*s) && *s >= 1.0).unwrap_or(1.0);
        if refused || pick.is_none() {
            return Err(fail("vault-goods"));
        }
        let n = match count {
            None | Some(Value::Null) => Some(stack),
            Some(v) => v.as_f64(),
        };
        match n {
            Some(n) if is_safe_integer(n) && n >= 1.0 && n <= stack => Ok(n),
            _ => Err(fail("bad-vault-count")),
        }
    }

    /// `vaultTake(slot, count)`'s check: the slot as the last read showed it, its `at`.
    pub fn vault_take_seen(&self, realm: bool, slot: &Value, character: Option<&str>) -> Result<Value, Value> {
        if !realm {
            return Err(fail("realm-only"));
        }
        let items = self.vault_now(character).and_then(|v| v.get("items")).and_then(Value::as_array);
        let seen = items.and_then(|it| it.iter().find(|x| x.get("slot").is_some_and(|s| js_same(s, slot))));
        match seen {
            Some(s) => Ok(s.get("at").cloned().unwrap_or(Value::Null)),
            None => Err(fail("guild-vault-empty")),
        }
    }

    /// `sellHall({ mapId, buildingKey })`: the building named (when both are whole), and the town to read again.
    pub fn sell_hall_target(&self, map_id: Option<f64>, building_key: Option<f64>) -> (Option<(f64, f64)>, Value) {
        let at = match (map_id, building_key) {
            (Some(m), Some(b)) if is_safe_integer(m) && is_safe_integer(b) => Some((m, b)),
            _ => None,
        };
        let town = match at {
            Some((m, _)) => json!(m),
            None => self
                .guild
                .get("hall")
                .and_then(|h| h.get("mapId"))
                .filter(|v| !v.is_null())
                .cloned()
                .unwrap_or(Value::Null),
        };
        (at, town)
    }

    /// The hall's town (`guild.hall.mapId`), for an act that tells it.
    pub fn hall_town(&self) -> Value {
        self.guild.get("hall").and_then(|h| h.get("mapId")).filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null)
    }

    /// `_hallTold(mapId, r)`: the town the host reads again, where a hall act landed.
    pub fn hall_told(map_id: &Value, r: &Value) -> Option<f64> {
        let m = map_id.as_f64().filter(|m| is_safe_integer(*m))?;
        truthy(r.get("ok")).then_some(m)
    }

    /// `setHallEntry(entry)`'s check.
    pub fn hall_entry_check(entry: &Value) -> Result<(), Value> {
        if entry.as_str().is_some_and(|e| GUILD_HALL_ENTRIES.contains(&e)) {
            Ok(())
        } else {
            Err(fail("bad-entry"))
        }
    }

    /// The request id a castle purchase or sale carries: the same while the same region is asked.
    pub fn castle_rid(&mut self, sell: bool, region: &Value, mint: &mut dyn FnMut() -> String) -> String {
        let ask = format!("{}:{}", if sell { "sell" } else { "buy" }, js_str(Some(region)));
        if self.castle_ask.as_ref().map(|(a, _)| a.as_str()) != Some(ask.as_str()) {
            self.castle_ask = Some((ask, mint()));
        }
        self.castle_ask.as_ref().map(|(_, r)| r.clone()).unwrap_or_default()
    }

    /// A castle act's answer: a landed one or a refusal lets its id go.
    pub fn castle_after(&mut self, rid: &str, r: &Value) {
        let err = if truthy(r.get("ok")) { None } else { r.get("error").filter(|e| truthy(Some(e))) };
        let go = truthy(r.get("ok")) || err.is_some_and(|e| !e.as_str().is_some_and(|e| LOST.contains(&e)));
        if go && self.castle_ask.as_ref().map(|(_, r)| r.as_str()) == Some(rid) {
            self.castle_ask = None;
        }
    }

    /// `setHeraldry(raw)`'s start: the heraldry made legal and the request id it carries.
    pub fn heraldry_start(
        &mut self,
        raw: Option<&Value>,
        mint: &mut dyn FnMut() -> String,
    ) -> Result<(Value, String), Value> {
        let h = heraldry_of(raw).ok_or_else(|| fail("bad-heraldry"))?;
        let key = js_json(&h);
        if self.heraldry_ask.as_ref().map(|(k, _)| k.as_str()) != Some(key.as_str()) {
            self.heraldry_ask = Some((key, mint()));
        }
        let rid = self.heraldry_ask.as_ref().map(|(_, r)| r.clone()).unwrap_or_default();
        Ok((h, rid))
    }

    /// The heraldry act's answer: a landed one or a refusal lets its id go.
    pub fn heraldry_after(&mut self, rid: &str, r: &Value) {
        let e = str_of(r.get("error"));
        let go = truthy(r.get("ok")) || guild_refused(e) || e.is_some_and(|e| HERALDRY_REFUSED.contains(&e));
        if go && self.heraldry_ask.as_ref().map(|(_, r)| r.as_str()) == Some(rid) {
            self.heraldry_ask = None;
        }
    }
}

/// `a === b` for two JSON values.
fn js_same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(_), _) | (Value::Object(_), _) => false,
        _ => a == b,
    }
}

/// The door calls of the acts that only send (`invite`, `answer`, ...), each as the JS hands its door.
pub mod calls {
    use super::{call, DoorCall};
    use serde_json::{json, Value};

    pub fn invite(c: &str, handle: &Value) -> DoorCall {
        call("invite", vec![json!(c), handle.clone()])
    }
    pub fn answer(c: &str, guild: &Value, accept: &Value) -> DoorCall {
        call("answer", vec![json!({ "character": c, "guild": guild, "accept": accept == &Value::Bool(true) })])
    }
    pub fn leave(c: &str) -> DoorCall {
        call("leave", vec![json!(c)])
    }
    pub fn remove(c: &str, member: &Value) -> DoorCall {
        call("remove", vec![json!(c), member.clone()])
    }
    pub fn rank(c: &str, member: &Value, rank: &Value) -> DoorCall {
        call("rank", vec![json!(c), member.clone(), rank.clone()])
    }
    pub fn rename_ranks(c: &str, names: &Value) -> DoorCall {
        call("ranks", vec![json!(c), names.clone()])
    }
    pub fn set_powers(c: &str, powers: &Value) -> DoorCall {
        call("powers", vec![json!(c), powers.clone()])
    }
    pub fn request_join(c: &str, tag: &Value) -> DoorCall {
        call("request", vec![json!(c), tag.clone()])
    }
    /// `character` is another of the account's characters, or none for the one playing.
    pub fn withdraw_request(c: &str, guild: &Value, character: Option<&str>) -> DoorCall {
        call("requestWithdraw", vec![json!(character.unwrap_or(c)), guild.clone()])
    }
    pub fn answer_request(c: &str, id: &Value, accept: &Value) -> DoorCall {
        call("requestAnswer", vec![json!(c), id.clone(), json!(accept == &Value::Bool(true))])
    }
    pub fn hand_over(c: &str, member: &Value) -> DoorCall {
        call("handOver", vec![json!(c), member.clone()])
    }
    pub fn disband(c: &str) -> DoorCall {
        call("disband", vec![json!(c)])
    }
    pub fn deposit(c: &str, gold: &Value, realm: Option<(Value, Value)>) -> DoorCall {
        let mut args = vec![json!(c), gold.clone()];
        if let Some((at, region)) = realm {
            args.extend([at, region]);
        }
        call("deposit", args)
    }
    pub fn withdraw(c: &str, gold: &Value, realm: Option<(Value, bool)>) -> DoorCall {
        let mut args = vec![json!(c), gold.clone()];
        if let Some((at, letter)) = realm {
            args.extend([at, json!(letter)]);
        }
        call("withdraw", args)
    }
    pub fn rename(c: &str, name: Option<&Value>, tag: Option<&Value>, rid: &str) -> DoorCall {
        let or_null = |v: Option<&Value>| v.cloned().unwrap_or(Value::Null);
        call("rename", vec![json!(c), or_null(name), or_null(tag), json!(rid)])
    }
    pub fn shop_buy(c: &str, ware: &Value, rid: &str) -> DoorCall {
        call("shopBuy", vec![json!(c), ware.clone(), json!(rid)])
    }
    pub fn logo(c: &str, image: &Value, rid: &str) -> DoorCall {
        call("logo", vec![json!(c), image.clone(), json!(rid)])
    }
    pub fn logo_withdraw(c: &str) -> DoorCall {
        call("logoWithdraw", vec![json!(c)])
    }
    pub fn logo_clear(c: &str) -> DoorCall {
        call("logoClear", vec![json!(c)])
    }
    pub fn vault_put(c: &str, at: &Value, pick: usize, item: &Value, count: f64) -> DoorCall {
        call("vaultPut", vec![json!({ "character": c, "realm": at, "pick": pick, "item": item, "count": count })])
    }
    pub fn vault_take(c: &str, realm: &Value, slot: &Value, count: Option<&Value>, at: &Value) -> DoorCall {
        let count = count.cloned().unwrap_or(Value::Null);
        call("vaultTake", vec![json!({ "character": c, "realm": realm, "slot": slot, "count": count, "at": at })])
    }
    pub fn vault_grant(c: &str, member: &Value, level: &Value, limit: Option<&Value>) -> DoorCall {
        call("vaultGrant", vec![json!(c), member.clone(), level.clone(), limit.cloned().unwrap_or(Value::Null)])
    }
    pub fn hall_buy(
        c: &str,
        map_id: &Value,
        building_key: &Value,
        region: &Value,
        price: &Value,
        layout: Option<&Value>,
    ) -> DoorCall {
        let layout = layout.cloned().unwrap_or(Value::Null);
        call(
            "hallBuy",
            vec![
                json!({ "character": c, "mapId": map_id, "buildingKey": building_key, "region": region, "price": price, "layout": layout }),
            ],
        )
    }
    pub fn hall_sell(c: &str, at: Option<(f64, f64)>) -> DoorCall {
        match at {
            Some((m, b)) => call("hallSell", vec![json!(c), json!({ "mapId": m, "buildingKey": b })]),
            None => call("hallSell", vec![json!(c)]),
        }
    }
    pub fn castle(c: &str, sell: bool, region: &Value, rid: &str) -> DoorCall {
        call(if sell { "castleSell" } else { "castleBuy" }, vec![json!(c), region.clone(), json!(rid)])
    }
    pub fn hall_entry(c: &str, entry: &Value) -> DoorCall {
        call("hallEntry", vec![json!(c), entry.clone()])
    }
    pub fn heraldry(c: &str, h: &Value, rid: &str) -> DoorCall {
        call("heraldry", vec![json!(c), h.clone(), json!(rid)])
    }
}
