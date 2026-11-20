//! The account client: `src/net/accountClient.js` `call` - the one door every account route goes through (its headers,
//! the page's D1 bookmark, the session's pass, the busy gate of `busyLaw.js`, the answer's one shape) - and
//! `accountTokenMinter` (one token a connect, reused within the minute, stretched through an overload, a failure's
//! cool, the sign-in line's wait). Both are pure here: [`AccountClient::ask`] says what to send and
//! [`AccountClient::answered`] / [`AccountClient::failed`] read what came back; [`TokenMinter`] says when to mint and
//! keeps what a mint answered. `account_io` runs them on reqwest.

pub mod door;
pub mod jsops;
pub mod refusals;

use crate::backoff::jittered;
use crate::js::{is_safe_integer, stringify};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

/// `DEFAULT_ACCOUNT_SERVICE`.
pub const DEFAULT_ACCOUNT_SERVICE: &str = "https://daggerfall-accounts.mackcothran.workers.dev";
/// `PRIVATE_NO_SERVICE`: the service on a private run - none (`.invalid` never resolves), so every call fails as an
/// unreachable service does and nothing of a private server reaches the realm.
pub const PRIVATE_NO_SERVICE: &str = "https://private.invalid";
/// `sessionPassLaw.js` SESSION_PASS_HEADER.
pub const SESSION_PASS_HEADER: &str = "x-session-pass";
/// The D1 bookmark's header.
pub const BOOKMARK_HEADER: &str = "x-d1-bookmark";

/// `busyLaw.js` BUSY_READS: the reads the busy gate holds back, by route and method.
pub const BUSY_READS: &[(&str, &str)] = &[
    ("/v1/homes/town", "POST"),
    ("/v1/homes/yards/cells", "POST"),
    ("/v1/homes/layouts", "POST"),
    ("/v1/homes/mine", "POST"),
    ("/v1/homes/rooms", "POST"),
    ("/v1/homes/decor", "POST"),
    ("/v1/prof/pixels", "POST"),
    ("/v1/seats/list", "POST"),
    ("/v1/market/vendors", "POST"),
    ("/v1/marks/balance", "POST"),
    ("/v1/guilds/invites", "POST"),
    ("/v1/realm/lineages", "POST"),
    ("/v1/realm/unions", "POST"),
    ("/v1/saves", "GET"),
    ("/v1/heartbeat", "POST"),
    ("/v1/prof/motherlodes", "POST"),
    ("/v1/towns/econ", "POST"),
    ("/v1/festival/town", "POST"),
    ("/v1/hunt/state", "POST"),
    ("/v1/prof/ground", "POST"),
];

/// `D1_BOOKMARK_READS`: the routes that carry the page's bookmark; every other call forgets it.
pub const D1_BOOKMARK_READS: &[(&str, &str)] = &[
    ("/v1/auth/token", "POST"),
    ("/v1/heartbeat", "POST"),
    ("/v1/account", "GET"),
    ("/v1/realm", "GET"),
    ("/v1/prof/state", "POST"),
    ("/v1/prof/motherlodes", "POST"),
    ("/v1/homes/town", "POST"),
    ("/v1/homes/mine", "POST"),
    ("/v1/homes/rooms", "POST"),
    ("/v1/homes/decor", "POST"),
    ("/v1/prof/pixels", "POST"),
    ("/v1/market/vendors", "POST"),
    ("/v1/marks/balance", "POST"),
    ("/v1/guilds/invites", "POST"),
    ("/v1/realm/lineages", "POST"),
    ("/v1/realm/unions", "POST"),
    ("/v1/saves", "GET"),
    ("/v1/arena/board", "POST"),
    ("/v1/festival/town", "POST"),
    ("/v1/hunt/state", "POST"),
    ("/v1/prof/ground", "POST"),
];

/// `PASS_MOVES`: the calls whose answer moves what a pass says.
pub const PASS_MOVES: &[&str] = &[
    "/v1/auth/register",
    "/v1/auth/login",
    "/v1/auth/recover",
    "/v1/auth/guest",
    "/v1/auth/logout",
    "/v1/account/password",
    "/v1/auth/discord/finish",
];

/// `busyLaw.js` BUSY_BASE_MS.
pub const BUSY_BASE_MS: f64 = 5000.0;
/// `busyLaw.js` BUSY_MAX_MS.
pub const BUSY_MAX_MS: f64 = 60_000.0;
/// `busyLaw.js` BUSY_HOLD_MS: how long a held read waits before it is answered `server`.
pub const BUSY_HOLD_MS: f64 = 250.0;
/// `TOKEN_REUSE_MS`.
pub const TOKEN_REUSE_MS: f64 = 60_000.0;
/// `TOKEN_STRETCH_MS`.
pub const TOKEN_STRETCH_MS: f64 = 240_000.0;
/// `MINT_COOL_MS`.
pub const MINT_COOL_MS: f64 = 2000.0;
/// `MINT_COOL_MAX_MS`.
pub const MINT_COOL_MAX_MS: f64 = 60_000.0;
/// `MINT_LINE_WAIT_MIN_MS`.
pub const MINT_LINE_WAIT_MIN_MS: f64 = 1000.0;
/// `MINT_LINE_WAIT_MAX_MS`.
pub const MINT_LINE_WAIT_MAX_MS: f64 = 30_000.0;
/// `MINT_LINE_JITTER`.
pub const MINT_LINE_JITTER: f64 = 0.1;
/// The route a token is minted at.
pub const TOKEN_ROUTE: &str = "/v1/auth/token";

fn listed(table: &[(&str, &str)], path: &str, method: &str) -> bool {
    table.iter().any(|(p, m)| *p == path && *m == method)
}

/// `busyRead`: a read the busy gate holds back.
pub fn busy_read(path: &str, method: &str) -> bool {
    listed(BUSY_READS, path, method)
}

/// `busyWaitMs`: the hold after `n` overload answers in a row, `r` in 0..1.
pub fn busy_wait_ms(n: u32, r: f64) -> f64 {
    let w = BUSY_MAX_MS.min(BUSY_BASE_MS * 2f64.powi(n.saturating_sub(1).min(64) as i32));
    crate::backoff::js_round(w / 2.0 + (w / 2.0) * r.clamp(0.0, 1.0))
}

/// `busyAnswer`: the service said it is overloaded.
pub fn busy_answer(status: u16, error: &str) -> bool {
    status == 503 && (error == "server" || error == "queue")
}

/// `retryAfterMs`: a Retry-After header of whole seconds, capped.
pub fn retry_after_ms(header: Option<&str>) -> f64 {
    let s = header
        .map(|h| h.trim_matches(js_space))
        .filter(|t| (1..=6).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_digit()));
    BUSY_MAX_MS.min(s.and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0) * 1000.0)
}

/// `lineHoldMs`: the hold a `queue` answer telling `wait` puts on the next mint.
pub fn line_hold_ms(wait: Option<&Value>, r: f64) -> f64 {
    let w = wait
        .and_then(Value::as_f64)
        .filter(|w| w.is_finite())
        .unwrap_or(MINT_LINE_WAIT_MIN_MS);
    let told = MINT_LINE_WAIT_MAX_MS.min(MINT_LINE_WAIT_MIN_MS.max(w));
    MINT_LINE_WAIT_MAX_MS.min(crate::backoff::js_round(
        told * (1.0 + MINT_LINE_JITTER * r),
    ))
}

/// `serviceBase`: the service a stored override names when it is an https address, else the default.
pub fn service_base(stored: Option<&str>) -> String {
    match stored {
        Some(v)
            if v.len() > "https://".len()
                && v.starts_with("https://")
                && !v.chars().any(js_space) =>
        {
            v.to_string()
        }
        _ => DEFAULT_ACCOUNT_SERVICE.to_string(),
    }
}

/// `serviceBase` with the page's run known: a private run (`privateServer.js` privateRunOn) reaches no service.
pub fn service_base_for(stored: Option<&str>, private_run: bool) -> String {
    if private_run {
        PRIVATE_NO_SERVICE.to_string()
    } else {
        service_base(stored)
    }
}

/// `accountRefusalText`: the English sentence for a refusal word; a word the table has not met is the service's
/// own trouble (`server`). `banned` is the table's own sentence: the one naming a heard ban's end is `safetyLaw.js`'s.
pub fn account_refusal_text(error: &str) -> &'static str {
    let find = |w: &str| {
        refusals::REFUSALS
            .iter()
            .find(|(k, _)| *k == w)
            .map(|(_, v)| *v)
    };
    find(error).or_else(|| find("server")).unwrap_or_default()
}

/// `nameWhyText`: the line said once when a mint signed the account's name where the player chose the character's,
/// or None where it did not. `who` is the mint's issued identity.
pub fn name_why_text(who: &Value) -> Option<String> {
    let why = who
        .get("nameWhy")
        .and_then(Value::as_str)
        .filter(|w| !w.is_empty())?;
    let word = who
        .get("nameWord")
        .and_then(Value::as_str)
        .filter(|w| !w.is_empty());
    let reason = match (why, word) {
        ("refused", Some(w)) => format!("the name filter reads it as \"{w}\""),
        _ => refusals::NAME_WHY_TEXT
            .iter()
            .find(|(k, _)| *k == why)
            .map_or("it cannot be used online", |(_, v)| *v)
            .to_string(),
    };
    let name = jsops::js_string(&who.get("name").cloned());
    Some(format!(
        "Your character's name cannot be shown online: {reason}. Others see you as {name}."
    ))
}

fn js_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

/// `D1_BOOKMARK_RE`.
fn mark_ok(m: &str) -> bool {
    let b = m.as_bytes();
    (1..=160).contains(&b.len())
        && b[0].is_ascii_alphanumeric()
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'-')
}

/// `D1_POSITION_RE`: three fixed-width hex fields, then a dash.
fn position_shape(m: &str) -> bool {
    let b = m.as_bytes();
    b.len() >= 27
        && [0usize, 9, 18].iter().all(|&s| {
            b[s..s + 8]
                .iter()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c))
                && b[s + 8] == b'-'
        })
}

/// `newerMark`: D1's own shape orders by its first 26 characters; another shape is taken as newest.
fn newer_mark(a: &str, b: &str) -> bool {
    !(position_shape(a) && position_shape(b)) || a[..26] >= b[..26]
}

fn some_secret(secret: Option<&str>) -> Option<&str> {
    secret.filter(|s| !s.is_empty())
}

/// One request to send.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    /// `${base}${path}`.
    pub url: String,
    /// GET or POST.
    pub method: &'static str,
    /// The headers, in the JS's order.
    pub headers: Vec<(&'static str, String)>,
    /// The JSON body of a POST.
    pub body: Option<String>,
    /// Finish the call after the page is gone.
    pub keepalive: bool,
}

/// A call on the wire: what its answer is read against.
#[derive(Debug, Clone)]
pub struct Call {
    path: String,
    method: &'static str,
    secret: Option<String>,
    read: bool,
    era: u64,
    sent_at: f64,
}

/// What [`AccountClient::ask`] says.
#[derive(Debug, Clone)]
pub enum Asked {
    /// The busy gate holds this read: wait [`BUSY_HOLD_MS`], then answer [`AccountClient::held_answer`].
    Held,
    /// Send the request; read its answer with the call.
    Go(Request, Call),
}

/// A call that could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// It timed out (`TimeoutError`).
    Timeout,
    /// It was aborted (`AbortError`).
    Aborted,
    /// Anything else: no connection, a preflight refused.
    Network,
}

/// The service's answer.
#[derive(Debug, Clone, Default)]
pub struct Answer {
    /// The HTTP status.
    pub status: u16,
    /// The headers the client reads, by lower-case name.
    pub headers: Vec<(String, String)>,
    /// The body read as JSON, or None when it could not be.
    pub body: Option<Value>,
}

impl Answer {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// What an answer said for the page's other ears.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// A home bought, held or given up: its signed order, for the hub.
    HomeOrder(String),
    /// A yard that moved, for the hub.
    YardOrder(String),
    /// Discord's word on the account went stale: offer the sign-in.
    DiscordAgain,
    /// A ban's end and reason, the service's last word on it.
    Banned { until: f64, reason: Option<String> },
}

/// The page's account state across calls: the busy gate, the D1 bookmark and the session pass.
#[derive(Debug, Default)]
pub struct AccountClient {
    busy_n: u32,
    busy_until: f64,
    mark: Option<(Option<String>, String)>,
    era: u64,
    pass: Option<(String, String)>,
    heard: Vec<Heard>,
}

impl AccountClient {
    /// A fresh page.
    pub fn new() -> Self {
        Self::default()
    }

    /// `busyUntil`: when the held reads may be asked again (0 when the service said nothing).
    pub fn busy_until(&self) -> f64 {
        self.busy_until
    }

    /// `d1BookmarkFor`.
    pub fn bookmark_for(&self, secret: Option<&str>) -> Option<&str> {
        let s = some_secret(secret)?;
        self.mark
            .as_ref()
            .filter(|(ms, _)| ms.as_deref() == Some(s))
            .map(|(_, m)| m.as_str())
    }

    /// `sessionPassFor`.
    pub fn pass_for(&self, secret: Option<&str>) -> Option<&str> {
        let s = some_secret(secret)?;
        self.pass
            .as_ref()
            .filter(|(ps, _)| ps == s)
            .map(|(_, p)| p.as_str())
    }

    /// `forgetD1Bookmark`.
    pub fn forget_bookmark(&mut self) {
        self.mark = None;
        self.era += 1;
    }

    /// `forgetSessionPass`.
    pub fn forget_pass(&mut self) {
        self.pass = None;
    }

    /// What the answers said for other ears, in order.
    pub fn take_heard(&mut self) -> Vec<Heard> {
        std::mem::take(&mut self.heard)
    }

    fn note_bookmark(&mut self, secret: Option<&str>, mark: &str) {
        let Some(s) = some_secret(secret) else {
            return;
        };
        if !mark_ok(mark) {
            return;
        }
        let keep = match &self.mark {
            Some((ms, m)) => ms.as_deref() != Some(s) || newer_mark(mark, m),
            None => true,
        };
        if keep {
            self.mark = Some((Some(s.to_string()), mark.to_string()));
        }
    }

    /// The answer a held read gets.
    pub fn held_answer() -> Value {
        json!({"ok": false, "error": "server", "status": 503, "busy": true})
    }

    /// `call`, up to the fetch: what to send to `base` + `path` (a POST when `body` is given), or that the busy gate
    /// holds it.
    pub fn ask(
        &mut self,
        base: &str,
        secret: Option<&str>,
        path: &str,
        body: Option<&Value>,
        keepalive: bool,
        now: f64,
    ) -> Asked {
        let secret = some_secret(secret);
        let method = if body.is_some() { "POST" } else { "GET" };
        if busy_read(path, method) && now < self.busy_until {
            return Asked::Held;
        }
        let mut headers = vec![("accept", "application/json".to_string())];
        if body.is_some() {
            headers.push(("content-type", "application/json".into()));
        }
        if let Some(s) = secret {
            headers.push(("authorization", format!("Bearer {s}")));
        }
        let read = listed(D1_BOOKMARK_READS, path, method);
        if !read {
            self.forget_bookmark();
        }
        if let Some(m) = self.bookmark_for(secret) {
            headers.push((BOOKMARK_HEADER, m.to_string()));
        }
        if let Some(p) = self.pass_for(secret) {
            headers.push((SESSION_PASS_HEADER, p.to_string()));
        }
        let req = Request {
            url: format!("{base}{path}"),
            method,
            headers,
            body: body.map(stringify),
            keepalive,
        };
        Asked::Go(
            req,
            Call {
                path: path.into(),
                method,
                secret: secret.map(str::to_string),
                read,
                era: self.era,
                sent_at: now,
            },
        )
    }

    /// The call could not be made: `{ok: false, error: 'offline'}`, the bookmark and pass let go as the JS does, and a
    /// read that timed out is the overload's word.
    pub fn failed(
        &mut self,
        call: &Call,
        failure: Failure,
        now: f64,
        rand: &mut dyn FnMut() -> f64,
    ) -> Value {
        let kept = matches!(failure, Failure::Timeout | Failure::Aborted);
        if !call.read || !kept {
            self.forget_bookmark();
        }
        if !kept {
            self.forget_pass();
        }
        if failure == Failure::Timeout
            && busy_read(&call.path, call.method)
            && call.sent_at >= self.busy_until
        {
            let n = self.busy_n + 1;
            self.busy_n = n;
            self.busy_until = now + busy_wait_ms(n, rand());
        }
        json!({"ok": false, "error": "offline"})
    }

    /// The service answered: the call's result, in the JS's shape.
    pub fn answered(
        &mut self,
        call: &Call,
        res: &Answer,
        now: f64,
        rand: &mut dyn FnMut() -> f64,
    ) -> Value {
        let secret = call.secret.as_deref();
        if PASS_MOVES.contains(&call.path.as_str()) {
            self.forget_pass();
        } else if let (Some(s), Some(p)) = (
            secret,
            res.header(SESSION_PASS_HEADER).filter(|p| !p.is_empty()),
        ) {
            self.pass = Some((s.to_string(), p.to_string()));
        }
        let said = res.header(BOOKMARK_HEADER).map(str::to_string);
        if !call.read {
            self.forget_bookmark();
        } else if call.era == self.era {
            match said {
                None => {
                    if self
                        .mark
                        .as_ref()
                        .is_some_and(|(ms, _)| ms.as_deref() == secret)
                    {
                        self.forget_bookmark();
                    }
                }
                Some(m) => self.note_bookmark(secret, &m),
            }
        }
        let data = res.body.as_ref();
        let ok = (200..300).contains(&res.status);
        if !ok {
            let error = data
                .and_then(|d| d.get("error"))
                .and_then(Value::as_str)
                .unwrap_or("server")
                .to_string();
            if error == "auth" {
                self.forget_pass();
            }
            if error == "discord-again" {
                self.heard.push(Heard::DiscordAgain);
            }
            if busy_answer(res.status, &error) {
                let after = retry_after_ms(res.header("retry-after"));
                let again = call.sent_at >= self.busy_until;
                let n = if again { self.busy_n + 1 } else { self.busy_n };
                let wait = if again { busy_wait_ms(n, rand()) } else { 0.0 };
                self.busy_n = n;
                self.busy_until = self.busy_until.max(now + wait.max(after));
            }
            return self.refusal(error, data, res.status);
        }
        let Some(data) = data else {
            if res.status != 204 {
                self.forget_bookmark();
                return json!({"ok": false, "error": "offline", "unknown": true, "status": res.status});
            }
            return json!({"ok": true, "data": null, "status": res.status});
        };
        if busy_read(&call.path, call.method) {
            self.busy_n = 0;
        }
        if let Some(orders) = data.get("homeOrders").and_then(Value::as_array) {
            for o in orders
                .iter()
                .filter_map(Value::as_str)
                .filter(|o| !o.is_empty())
            {
                self.heard.push(Heard::HomeOrder(o.to_string()));
            }
        }
        if let Some(y) = data.get("yardOrder").and_then(Value::as_str) {
            self.heard.push(Heard::YardOrder(y.to_string()));
        }
        json!({"ok": true, "data": data, "status": res.status})
    }

    fn refusal(&mut self, error: String, data: Option<&Value>, status: u16) -> Value {
        let get = |k: &str| data.and_then(|d| d.get(k));
        let mut r = Map::new();
        r.insert("ok".into(), json!(false));
        r.insert("error".into(), json!(error));
        for k in ["why", "seq", "at", "card", "position", "wait"] {
            let v = get(k);
            let fits = if matches!(k, "why" | "card") {
                v.is_some_and(Value::is_string)
            } else {
                is_safe_integer(v)
            };
            if let (true, Some(v)) = (fits, v) {
                r.insert(k.into(), v.clone());
            }
        }
        if let Some(keeps) = get("keeps").and_then(Value::as_array) {
            r.insert(
                "keeps".into(),
                Value::Array(
                    keeps
                        .iter()
                        .filter(|k| k.is_string())
                        .take(16)
                        .cloned()
                        .collect(),
                ),
            );
        }
        for k in ["cakes", "bowls"] {
            if is_safe_integer(get(k)) {
                r.insert(k.into(), get(k).cloned().unwrap_or(Value::Null));
            }
        }
        if let Some(rs) = get("rs").filter(|v| v.is_string()) {
            r.insert("rs".into(), rs.clone());
        }
        if error == "banned" {
            let until = get("until")
                .filter(|u| is_safe_integer(Some(u)))
                .and_then(Value::as_f64)
                .filter(|u| *u > 0.0);
            let reason = get("reason")
                .and_then(Value::as_str)
                .map(|s| s.trim_matches(js_space))
                .filter(|s| !s.is_empty())
                .map(|s| {
                    let u: Vec<u16> = s.encode_utf16().take(200).collect();
                    String::from_utf16_lossy(&u)
                });
            if let Some(u) = until {
                r.insert("until".into(), json!(u));
                if let Some(why) = &reason {
                    r.insert("reason".into(), json!(why));
                }
                self.heard.push(Heard::Banned { until: u, reason });
            }
        }
        r.insert("status".into(), json!(status));
        Value::Object(r)
    }
}

#[derive(Debug, Clone)]
struct Held {
    token: String,
    secret: String,
    character: Option<String>,
    at: f64,
    sent: f64,
    rooms: HashSet<String>,
}

#[derive(Debug, Clone)]
struct Cool {
    secret: Option<String>,
    fails: u32,
    until: f64,
    why: Option<String>,
}

/// One mint on the wire, to answer with [`TokenMinter::finish`].
#[derive(Debug, Clone, PartialEq)]
pub struct Flight {
    id: u64,
    era: u64,
    sent: f64,
    /// The sign-in it mints for.
    pub secret: String,
    /// The character it names, if any (the route's body).
    pub named: Option<String>,
}

impl Flight {
    /// The mint route's body: the character named, and the guild asked with it.
    pub fn body(&self) -> Value {
        match &self.named {
            Some(c) => json!({"character": c, "guild": true}),
            None => json!({}),
        }
    }
}

/// What [`TokenMinter::ask`] says.
#[derive(Debug, Clone, PartialEq)]
pub enum MintAsk {
    /// This token, now.
    Token(String),
    /// None: [`TokenMinter::last_why`] says why.
    Refused,
    /// A mint is on the wire: wait for it, then ask again with `waited`.
    Wait,
    /// Mint: send the flight, then [`TokenMinter::finish`].
    Mint(Flight),
}

/// `accountTokenMinter`'s laws, without its wire.
#[derive(Debug)]
pub struct TokenMinter {
    held: Option<Held>,
    minting: Option<u64>,
    flights: u64,
    forgets: u64,
    cool: Cool,
    last_why: Option<String>,
}

impl Default for TokenMinter {
    fn default() -> Self {
        Self {
            held: None,
            minting: None,
            flights: 0,
            forgets: 0,
            cool: Cool {
                secret: None,
                fails: 0,
                until: f64::NEG_INFINITY,
                why: None,
            },
            last_why: None,
        }
    }
}

impl TokenMinter {
    /// A minter with nothing held.
    pub fn new() -> Self {
        Self::default()
    }

    /// `lastWhy`: why the last ask got no token.
    pub fn last_why(&self) -> Option<&str> {
        self.last_why.as_deref()
    }

    /// Whether a mint is on the wire.
    pub fn minting(&self) -> bool {
        self.minting.is_some()
    }

    fn stretching(&self, secret: &str, busy: bool) -> bool {
        (self.cool.secret.as_deref() == Some(secret)
            && (self.cool.fails > 0 || self.cool.why.as_deref() == Some("queue")))
            || busy
    }

    fn lives(&self, t: f64, secret: &str, busy: bool) -> bool {
        self.held.as_ref().is_some_and(|h| {
            t - h.at < TOKEN_REUSE_MS
                || (self.stretching(secret, busy) && t - h.sent < TOKEN_STRETCH_MS)
        })
    }

    fn reuse(
        &self,
        room: Option<&str>,
        secret: &str,
        named: Option<&str>,
        now: f64,
        busy: bool,
    ) -> Option<String> {
        let h = self.held.as_ref()?;
        let room = room?;
        if h.rooms.contains(room) || h.secret != secret || h.character.as_deref() != named {
            return None;
        }
        self.lives(now, secret, busy).then(|| h.token.clone())
    }

    fn cooling(&self, secret: &str, now: f64) -> bool {
        self.cool.secret.as_deref() == Some(secret) && now < self.cool.until
    }

    fn start(&mut self, secret: &str, named: Option<&str>, now: f64) -> Flight {
        self.flights += 1;
        self.minting = Some(self.flights);
        Flight {
            id: self.flights,
            era: self.forgets,
            sent: now,
            secret: secret.into(),
            named: named.map(str::to_string),
        }
    }

    /// A room asks for a token. `secret` is the stored sign-in's, `named` the character brought online, `busy` the
    /// page's busy gate holding now; `waited` when this asker waited out a flight ([`MintAsk::Wait`]).
    pub fn ask(
        &mut self,
        room: Option<&str>,
        secret: Option<&str>,
        named: Option<&str>,
        now: f64,
        busy: bool,
        waited: bool,
    ) -> MintAsk {
        let Some(secret) = some_secret(secret) else {
            self.last_why = Some("no-session".into());
            return MintAsk::Refused;
        };
        if let Some(t) = self.reuse(room, secret, named, now, busy) {
            self.last_why = None;
            return MintAsk::Token(t);
        }
        if !waited && self.minting.is_some() {
            return MintAsk::Wait;
        }
        if self.cooling(secret, now) {
            self.last_why = self.cool.why.clone();
            return MintAsk::Refused;
        }
        MintAsk::Mint(self.start(secret, named, now))
    }

    /// A flight answered: `res` is the mint route's call result. The token, if one came; `true` in the second place
    /// when the service no longer honours the sign-in (`auth`: forget the stored session).
    pub fn finish(
        &mut self,
        flight: &Flight,
        res: &Value,
        now: f64,
        rand: &mut dyn FnMut() -> f64,
    ) -> (Option<String>, bool) {
        let ok = res["ok"] == json!(true);
        let token = if ok {
            res["data"]
                .get("token")
                .and_then(Value::as_str)
                .map(str::to_string)
        } else {
            None
        };
        let wait = if ok { None } else { res.get("wait").cloned() };
        let error = res.get("error").and_then(Value::as_str);
        self.last_why = match (&token, ok) {
            (Some(_), _) => None,
            (None, true) => Some("refused".into()),
            (None, false) => Some(error.unwrap_or("refused").to_string()),
        };
        if let Some(t) = &token {
            if flight.era == self.forgets {
                self.held = Some(Held {
                    token: t.clone(),
                    secret: flight.secret.clone(),
                    character: flight.named.clone(),
                    at: now,
                    sent: flight.sent,
                    rooms: HashSet::new(),
                });
            }
            self.cool = Cool {
                secret: None,
                fails: 0,
                until: f64::NEG_INFINITY,
                why: None,
            };
        } else if self.last_why.as_deref() == Some("queue") {
            let fails = if self.cool.secret.as_deref() == Some(&flight.secret) {
                self.cool.fails
            } else {
                0
            };
            self.cool = Cool {
                secret: Some(flight.secret.clone()),
                fails,
                until: now + line_hold_ms(wait.as_ref(), rand()),
                why: Some("queue".into()),
            };
        } else {
            if self.last_why.as_deref() == Some("banned") {
                self.held = None;
            }
            let fails = if self.cool.secret.as_deref() == Some(&flight.secret) {
                self.cool.fails + 1
            } else {
                1
            };
            let base = MINT_COOL_MAX_MS
                .min(MINT_COOL_MS * 2f64.powi(fails.saturating_sub(1).min(64) as i32));
            self.cool = Cool {
                secret: Some(flight.secret.clone()),
                fails,
                until: now + jittered(base, rand()),
                why: self.last_why.clone(),
            };
        }
        if self.minting == Some(flight.id) {
            self.minting = None;
        }
        (token, !ok && error == Some("auth"))
    }

    /// `opened`: a hello carried `token` into `room`; that room is minted afresh from now on.
    pub fn opened(&mut self, room: &str, token: &str) {
        if let Some(h) = self.held.as_mut().filter(|h| h.token == token) {
            h.rooms.insert(room.to_string());
        }
    }

    /// `unopened`: the relay refused the hello unread; the room may be handed the token again.
    pub fn unopened(&mut self, room: &str, token: &str) {
        if let Some(h) = self.held.as_mut().filter(|h| h.token == token) {
            h.rooms.remove(room);
        }
    }

    /// `coolMs`: how long this sign-in's next mint is still held off.
    pub fn cool_ms(&self, secret: Option<&str>, now: f64) -> f64 {
        match some_secret(secret) {
            Some(s) if self.cool.secret.as_deref() == Some(s) => (self.cool.until - now).max(0.0),
            _ => 0.0,
        }
    }

    /// `holds`: whether `room` would be handed a token now, nothing on the wire.
    pub fn holds(
        &self,
        room: Option<&str>,
        secret: Option<&str>,
        named: Option<&str>,
        now: f64,
        busy: bool,
    ) -> bool {
        some_secret(secret).is_some_and(|s| self.reuse(room, s, named, now, busy).is_some())
    }

    /// `ahead`: a place change into `room` is coming within `within_ms`; a flight to send now when the token held
    /// could not open it by then.
    #[allow(clippy::too_many_arguments)]
    pub fn ahead(
        &mut self,
        room: Option<&str>,
        within_ms: f64,
        secret: Option<&str>,
        named: Option<&str>,
        now: f64,
        busy: bool,
    ) -> Option<Flight> {
        let secret = some_secret(secret)?;
        if self.minting.is_some() || self.cooling(secret, now) {
            return None;
        }
        let by = now
            + if within_ms.is_finite() {
                within_ms.max(0.0)
            } else {
                0.0
            };
        let opens = self.held.as_ref().is_some_and(|h| {
            h.secret == secret
                && h.character.as_deref() == named
                && !room.is_some_and(|r| h.rooms.contains(r))
        }) && self.lives(by, secret, busy);
        if opens {
            return None;
        }
        Some(self.start(secret, named, now))
    }

    /// `forget`: the held token let go, and any flight's answer held for no other room.
    pub fn forget(&mut self) {
        self.held = None;
        self.forgets += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gate_reads_retry_after_and_waits_double() {
        assert_eq!(retry_after_ms(Some(" 3 ")), 3000.0);
        assert_eq!(retry_after_ms(Some("200")), 60_000.0);
        assert_eq!(retry_after_ms(Some("1.5")), 0.0);
        assert_eq!(busy_wait_ms(1, 1.0), 5000.0);
        assert_eq!(busy_wait_ms(3, 0.0), 10_000.0);
        assert_eq!(busy_wait_ms(99, 1.0), 60_000.0);
    }

    #[test]
    fn a_stored_service_must_be_https() {
        assert_eq!(
            service_base(Some("https://acct.example")),
            "https://acct.example"
        );
        assert_eq!(
            service_base(Some("http://acct.example")),
            DEFAULT_ACCOUNT_SERVICE
        );
        assert_eq!(service_base(Some("https://a b")), DEFAULT_ACCOUNT_SERVICE);
        assert_eq!(service_base(None), DEFAULT_ACCOUNT_SERVICE);
    }

    #[test]
    fn marks_order_by_position() {
        assert!(newer_mark(
            "00000002-00000002-00000003-c",
            "00000001-00000002-00000003-a"
        ));
        assert!(!newer_mark(
            "00000000-00000002-00000003-b",
            "00000001-00000002-00000003-a"
        ));
        assert!(newer_mark("other", "00000001-00000002-00000003-a"));
        assert!(!mark_ok("not a mark!"));
    }
}
