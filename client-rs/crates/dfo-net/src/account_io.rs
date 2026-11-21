//! The account client on the wire: [`Account::call`] runs `src/net/accountClient.js` `call` through a [`Transport`] (reqwest
//! in the game, [`HttpTransport`]), and [`Minter`] runs `accountTokenMinter` - one flight a sign-in, shared by every
//! room asking while it flies. The laws are `account`'s; this file only waits.

use crate::account::{AccountClient, Answer, Asked, Failure, MintAsk, TokenMinter, BUSY_HOLD_MS, TOKEN_ROUTE};
use crate::relay::MinterHooks;
use futures_util::future::{BoxFuture, FutureExt, Shared};
use serde_json::Value;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// Sends one request and reads its answer.
pub trait Transport: Send + Sync {
    /// The answer, or why there was none.
    fn send(&self, req: crate::account::Request) -> BoxFuture<'static, Result<Answer, Failure>>;
}

/// The headers an answer is read for.
const READ_HEADERS: [&str; 3] = [crate::account::SESSION_PASS_HEADER, crate::account::BOOKMARK_HEADER, "retry-after"];

/// reqwest, with a whole-call timeout.
#[derive(Clone)]
pub struct HttpTransport {
    client: reqwest::Client,
    timeout: Duration,
}

impl HttpTransport {
    /// A transport whose calls time out after `timeout`.
    pub fn new(timeout: Duration) -> Self {
        Self { client: reqwest::Client::new(), timeout }
    }
}

impl Transport for HttpTransport {
    fn send(&self, req: crate::account::Request) -> BoxFuture<'static, Result<Answer, Failure>> {
        let method = match req.method {
            "POST" => reqwest::Method::POST,
            "PUT" => reqwest::Method::PUT,
            _ => reqwest::Method::GET,
        };
        let mut b = self.client.request(method, &req.url).timeout(self.timeout);
        for (k, v) in &req.headers {
            b = b.header(*k, v);
        }
        if let Some(body) = req.body {
            b = b.body(body);
        }
        async move {
            let res = b.send().await.map_err(|e| if e.is_timeout() { Failure::Timeout } else { Failure::Network })?;
            let status = res.status().as_u16();
            let headers = READ_HEADERS
                .iter()
                .filter_map(|k| {
                    res.headers().get(*k).and_then(|v| v.to_str().ok()).map(|v| (k.to_string(), v.to_string()))
                })
                .collect();
            // a body cut off mid-way is an unreadable one, as `res.json()` throwing is
            let body = match res.bytes().await {
                Ok(b) => serde_json::from_slice(&b).ok(),
                Err(_) => None,
            };
            Ok(Answer { status, headers, body })
        }
        .boxed()
    }
}

type Rand = Box<dyn FnMut() -> f64 + Send>;
type Clock = Arc<dyn Fn() -> f64 + Send + Sync>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The page's account client: one busy gate, bookmark and pass for every call.
#[derive(Clone)]
pub struct Account {
    transport: Arc<dyn Transport>,
    /// The service's address (`serviceBase`).
    pub base: String,
    state: Arc<Mutex<AccountClient>>,
    rand: Arc<Mutex<Rand>>,
    clock: Clock,
}

impl Account {
    /// A client for `base`, on `transport`, its clock in ms and its jitter from `rand`.
    pub fn new(transport: Arc<dyn Transport>, base: String, clock: Clock, rand: Rand) -> Self {
        Self {
            transport,
            base,
            state: Arc::new(Mutex::new(AccountClient::new())),
            rand: Arc::new(Mutex::new(rand)),
            clock,
        }
    }

    /// The shared state, for a reader of the gate, the bookmark or what the answers said.
    pub fn state(&self) -> MutexGuard<'_, AccountClient> {
        lock(&self.state)
    }

    fn now(&self) -> f64 {
        (self.clock)()
    }

    /// `call`: a GET of `path`, or a POST of `body`, under `secret`. Never fails: every arm answers the one shape.
    pub async fn call(&self, secret: Option<&str>, path: &str, body: Option<&Value>, keepalive: bool) -> Value {
        self.call_within(secret, path, body, keepalive, None).await
    }

    /// `call` given up after `wait` (`waitedPost`'s `AbortSignal.timeout`): the fetch rejects with a `TimeoutError`, so
    /// it is answered as a timeout is - `offline`, the pass kept, a held read's gate armed.
    pub async fn call_within(
        &self,
        secret: Option<&str>,
        path: &str,
        body: Option<&Value>,
        keepalive: bool,
        wait: Option<Duration>,
    ) -> Value {
        let asked = lock(&self.state).ask(&self.base, secret, path, body, keepalive, self.now());
        let (req, call) = match asked {
            Asked::Held => {
                tokio::time::sleep(Duration::from_millis(BUSY_HOLD_MS as u64)).await;
                return AccountClient::held_answer();
            }
            Asked::Go(req, call) => (req, call),
        };
        let sent = self.transport.send(req);
        let res = match wait {
            Some(w) => tokio::time::timeout(w, sent).await.unwrap_or(Err(Failure::Timeout)),
            None => sent.await,
        };
        let now = self.now();
        let mut rand = lock(&self.rand);
        let mut state = lock(&self.state);
        match res {
            Ok(a) => state.answered(&call, &a, now, &mut *rand),
            Err(f) => state.failed(&call, f, now, &mut *rand),
        }
    }
}

impl Account {
    /// `realmAsk`'s put (realmSaves.js realmPut): the save's text under the session's headers, answered in `call`'s
    /// one shape.
    pub async fn put_save(&self, secret: Option<&str>, put: &crate::realm_saves::PutAsk) -> Value {
        let asked = lock(&self.state).ask(&self.base, secret, &put.path, Some(&Value::Null), false, self.now());
        let (mut req, call) = match asked {
            Asked::Held => return AccountClient::held_answer(),
            Asked::Go(req, call) => (req, call),
        };
        req.method = "PUT";
        req.headers.retain(|(k, _)| *k != "content-type");
        req.headers.extend(put.headers.iter().cloned());
        req.body = Some(put.body.clone());
        let res = self.transport.send(req).await;
        let now = self.now();
        let mut rand = lock(&self.rand);
        let mut state = lock(&self.state);
        match res {
            Ok(a) => state.answered(&call, &a, now, &mut *rand),
            Err(f) => state.failed(&call, f, now, &mut *rand),
        }
    }
}

/// Where the minter reads the sign-in and the character brought online.
pub trait SignIn: Send + Sync {
    /// The stored session's secret, if signed in.
    fn secret(&self) -> Option<String>;
    /// The character the next mint names.
    fn named(&self) -> Option<String>;
    /// The service no longer honours the sign-in (`auth`): forget it.
    fn forget(&self);
    /// A token came for the sign-in `secret`: its answer's data, for the page's picture of who it is (`onIssued`).
    fn issued(&self, _data: &Value, _secret: &str) {}
}

/// `accountTokenMinter` on the wire.
#[derive(Clone)]
pub struct Minter {
    account: Account,
    sign_in: Arc<dyn SignIn>,
    laws: Arc<Mutex<TokenMinter>>,
    flight: Arc<Mutex<Option<Shared<BoxFuture<'static, ()>>>>>,
}

impl Minter {
    /// A minter minting through `account` for whoever `sign_in` says.
    pub fn new(account: Account, sign_in: Arc<dyn SignIn>) -> Self {
        Self { account, sign_in, laws: Arc::new(Mutex::new(TokenMinter::new())), flight: Arc::new(Mutex::new(None)) }
    }

    fn busy(&self, now: f64) -> bool {
        now < self.account.state().busy_until()
    }

    /// `lastWhy`.
    pub fn last_why(&self) -> Option<String> {
        lock(&self.laws).last_why().map(str::to_string)
    }

    /// A token for `room`, or None with [`Minter::last_why`] saying why.
    pub async fn mint(&self, room: Option<&str>) -> Option<String> {
        let secret = self.sign_in.secret();
        let named = self.sign_in.named();
        let mut waited = false;
        loop {
            let now = self.account.now();
            let busy = self.busy(now);
            // the flight is kept while the laws are held: no asker sees `minting` without the flight to wait on
            let next = {
                let mut laws = lock(&self.laws);
                match laws.ask(room, secret.as_deref(), named.as_deref(), now, busy, waited) {
                    MintAsk::Token(t) => return Some(t),
                    MintAsk::Refused => return None,
                    MintAsk::Wait => Err(lock(&self.flight).clone()),
                    MintAsk::Mint(flight) => {
                        let (tx, rx) = tokio::sync::oneshot::channel();
                        Ok((self.fly(flight, Some(tx)), rx))
                    }
                }
            };
            match next {
                Err(waiting) => {
                    if let Some(f) = waiting {
                        f.await;
                    }
                    waited = true;
                }
                Ok((fut, rx)) => {
                    // on the runtime: an asker that gives up (TOKEN_WAIT_MS) leaves the flight to land for the rooms after it
                    tokio::spawn(fut);
                    return rx.await.ok().flatten();
                }
            }
        }
    }

    /// Send `flight`: its answer kept by the laws, its token handed to `tx`.
    fn fly(
        &self,
        flight: crate::account::Flight,
        tx: Option<tokio::sync::oneshot::Sender<Option<String>>>,
    ) -> Shared<BoxFuture<'static, ()>> {
        let me = self.clone();
        let fut = async move {
            let res = me.account.call(Some(&flight.secret), TOKEN_ROUTE, Some(&flight.body()), false).await;
            let now = me.account.now();
            let (token, auth) = {
                let mut rand = lock(&me.account.rand);
                lock(&me.laws).finish(&flight, &res, now, &mut *rand)
            };
            if auth {
                me.sign_in.forget();
            }
            if token.is_some() {
                me.sign_in.issued(&res["data"], &flight.secret);
            }
            if let Some(tx) = tx {
                let _ = tx.send(token);
            }
        }
        .boxed()
        .shared();
        *lock(&self.flight) = Some(fut.clone());
        fut
    }

    /// The flight on the wire, if any, run to its end.
    pub async fn settle(&self) {
        let f = lock(&self.flight).clone();
        if let Some(f) = f {
            f.await;
        }
    }

    /// `ahead`: a place change into `room` is coming within `within_ms`; true when a mint went (on the runtime).
    pub fn ahead(&self, room: Option<&str>, within_ms: f64) -> bool {
        let now = self.account.now();
        let busy = self.busy(now);
        let fut = {
            let mut laws = lock(&self.laws);
            let flight = laws.ahead(
                room,
                within_ms,
                self.sign_in.secret().as_deref(),
                self.sign_in.named().as_deref(),
                now,
                busy,
            );
            flight.map(|f| self.fly(f, None))
        };
        match fut {
            Some(f) => {
                tokio::spawn(f);
                true
            }
            None => false,
        }
    }

    /// `opened`.
    pub fn opened(&self, room: &str, token: &str) {
        lock(&self.laws).opened(room, token);
    }

    /// `unopened`.
    pub fn unopened(&self, room: &str, token: &str) {
        lock(&self.laws).unopened(room, token);
    }

    /// `forget`.
    pub fn forget(&self) {
        lock(&self.laws).forget();
    }

    /// `coolMs`.
    pub fn cool_ms(&self) -> f64 {
        lock(&self.laws).cool_ms(self.sign_in.secret().as_deref(), self.account.now())
    }

    /// `holds`.
    pub fn holds(&self, room: Option<&str>) -> bool {
        let now = self.account.now();
        let busy = self.busy(now);
        lock(&self.laws).holds(room, self.sign_in.secret().as_deref(), self.sign_in.named().as_deref(), now, busy)
    }
}

/// `src/net/privateServer.js` privateServer: a private server's loopback relay (a `ws://` address `relayUrl` takes), or None.
pub fn private_server(url: &str) -> Option<String> {
    crate::rooms::relay_url(url).filter(|u| u.starts_with("ws://"))
}

const SUBJECT_KEY: &str = "dfo.privateSubject";

/// `src/net/privateServer.js` privateSubject: this device's account id on private servers - the kept one when it has the
/// shape (`p` and 24 hex), else one made of `fresh` (12 random bytes) and kept, as far as the store lets it.
pub fn private_subject(store: &dyn crate::identity::Storage, fresh: [u8; 12]) -> String {
    if let Some(kept) = store.get(SUBJECT_KEY) {
        let hex = kept.strip_prefix('p').unwrap_or_default();
        if hex.len() == 24 && hex.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return kept;
        }
    }
    let made: String = std::iter::once("p".to_string()).chain(fresh.iter().map(|b| format!("{b:02x}"))).collect();
    store.set(SUBJECT_KEY, &made);
    made
}

type Subject = Box<dyn Fn() -> String + Send + Sync>;
type ShownName = Box<dyn Fn() -> Value + Send + Sync>;

/// `src/net/privateServer.js` privateMinter: a private run signs in at its host - a guest token for this device and the
/// character's name (POST /private/token) - never at the account service. None on any failure, as the account
/// minter answers, so the session's own retry and refusal paths hold.
pub struct PrivateMinter {
    at: String,
    transport: Arc<dyn Transport>,
    subject: Subject,
    name: ShownName,
}

impl PrivateMinter {
    /// A minter at the private server `url` (its relay address), naming `subject()` and `name()` at each mint.
    pub fn new(url: &str, transport: Arc<dyn Transport>, subject: Subject, name: ShownName) -> Self {
        let http = match url.strip_prefix("ws") {
            Some(rest) => format!("http{rest}"),
            None => url.to_string(),
        };
        Self { at: format!("{http}/private/token"), transport, subject, name }
    }

    /// The token request, as it is sent now.
    pub fn request(&self) -> crate::account::Request {
        let name = (self.name)();
        let raw = if name.is_null() { String::new() } else { crate::account::jsops::js_string(&Some(name)) };
        let mut shown = dfo_wire::relay::law::core::sanitize_name_str(&raw);
        if shown.is_empty() {
            shown = "Traveller".into();
        }
        let body = serde_json::json!({ "s": (self.subject)(), "n": shown });
        crate::account::Request {
            url: self.at.clone(),
            method: "POST",
            headers: vec![("Content-Type", "application/json".into())],
            body: Some(crate::js::stringify(&body)),
            keepalive: false,
        }
    }

    /// A token, or None.
    pub async fn mint(&self) -> Option<String> {
        let res = self.transport.send(self.request()).await.ok()?;
        if !(200..300).contains(&res.status) {
            return None;
        }
        res.body?.get("tok")?.as_str().map(str::to_string)
    }
}

impl MinterHooks for Minter {
    fn cool_ms(&mut self) -> f64 {
        Minter::cool_ms(self)
    }
    fn holds(&mut self, room: &str) -> bool {
        Minter::holds(self, Some(room))
    }
}
