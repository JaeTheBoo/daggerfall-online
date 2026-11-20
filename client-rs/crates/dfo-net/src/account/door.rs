//! A route asked: what one account route sends ([`Ask`], built by `account_routes`) and the door it goes through. The
//! JS has four: `call` itself, a factory's session post (`sessionPost` / `waitedPost`: the kept session read at each
//! ask, `no-session` without one), and the save and POI doors (`realmAsk`, cloudSaves `ask`, poiService `put`), whose
//! own headers and answers are not ported - an [`Ask`] for them says what they send, and is not sent.

use crate::account_io::Account;
use crate::identity::{forget_session, stored_session, Storage};
use serde_json::{json, Value};
use std::time::Duration;

/// Which door a route goes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    /// `call`, under the secret it is handed.
    Call,
    /// A factory's post, under the kept session read at the ask; given up after `wait_ms` when it is waited.
    Session {
        /// `waitedPost`'s wait, or None for `sessionPost`.
        wait_ms: Option<u64>,
    },
    /// `realmSaves.js` realmAsk (not ported).
    Realm,
    /// `cloudSaves.js` ask (not ported).
    Cloud,
    /// `poiService.js` put (not ported).
    PoiPut,
    /// A plain fetch with no headers (a guild logo's picture).
    Plain,
}

/// One route asked: its method, path and body as the JS function sends them for the arguments it was given.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    /// The JS function (dfo-wire `Route::name`).
    pub route: &'static str,
    /// GET, POST, PUT or DELETE.
    pub method: &'static str,
    /// The path, its parameters filled (and a query, where the JS asks one).
    pub path: String,
    /// The JSON body; None when the JS's is falsy, which `call` sends as a GET.
    pub body: Option<Value>,
    /// A raw body (a save's text), for the save doors.
    pub raw: Option<String>,
    /// The door's extra headers (a realm checkpoint's lease, sequence and tile).
    pub headers: Vec<(&'static str, String)>,
    /// The door.
    pub door: Door,
    /// Sent with no secret whatever the session (the Discord sign-in).
    pub anonymous: bool,
    /// Finish the call after the page is gone.
    pub keepalive: bool,
    /// The one account a session post may go under (`as`); null or None for any.
    pub as_account: Option<Value>,
    /// An `auth` answer forgets the kept session (the lamp's and the questlines' claims).
    pub forget_on_auth: bool,
}

impl Ask {
    /// A route through `door`.
    pub fn new(route: &'static str, method: &'static str, path: String, door: Door) -> Self {
        Self {
            route,
            method,
            path,
            body: None,
            raw: None,
            headers: Vec::new(),
            door,
            anonymous: false,
            keepalive: false,
            as_account: None,
            forget_on_auth: false,
        }
    }
}

impl Ask {
    /// `call`'s body: sent as a POST when the JS's is truthy, else the call is a GET with none.
    pub fn set_call_body(&mut self, body: crate::account::jsops::J) {
        self.body = crate::account::jsops::body_of(body);
        self.method = if self.body.is_some() { "POST" } else { "GET" };
    }
}

/// Whose the ask is: a secret handed in (a JS `io`), or the kept session in a store (a factory's `storage`).
#[derive(Clone, Copy)]
pub enum Who<'a> {
    /// This secret, or none.
    Secret(Option<&'a str>),
    /// The session kept in this store, read now.
    Stored(&'a dyn Storage),
}

/// The answer a session post gives with no session to go under.
pub fn no_session() -> Value {
    json!({"ok": false, "error": "no-session"})
}

/// The answer an ask through a door not ported here gives: nothing is sent.
pub fn not_sent() -> Value {
    json!({"ok": false, "error": "offline", "unsent": true})
}

impl Ask {
    /// Send it through its door on `account`: always the one answer shape, never a panic.
    pub async fn send(&self, account: &Account, who: Who<'_>) -> Value {
        match self.door {
            Door::Call => {
                let stored;
                let secret = match who {
                    _ if self.anonymous => None,
                    Who::Secret(s) => s,
                    Who::Stored(store) => {
                        stored = crate::identity::stored_secret(store);
                        stored.as_deref()
                    }
                };
                account
                    .call(secret, &self.path, self.body.as_ref(), self.keepalive)
                    .await
            }
            Door::Session { wait_ms } => {
                let session = match who {
                    Who::Secret(s) => s.map(|s| json!({ "secret": s })),
                    Who::Stored(store) => stored_session(store),
                };
                let Some(s) = session else {
                    return no_session();
                };
                if let Some(a) = self.as_account.as_ref().filter(|a| !a.is_null()) {
                    if !crate::account::jsops::strict_eq(&s.get("id").cloned(), &Some(a.clone())) {
                        return no_session();
                    }
                }
                let secret = s["secret"].as_str().unwrap_or_default();
                let wait = wait_ms.map(Duration::from_millis);
                let res = account
                    .call_within(
                        Some(secret),
                        &self.path,
                        self.body.as_ref(),
                        self.keepalive,
                        wait,
                    )
                    .await;
                if self.forget_on_auth && res["error"] == "auth" {
                    if let Who::Stored(store) = who {
                        forget_session(store, Some(account));
                    }
                }
                res
            }
            Door::Realm | Door::Cloud | Door::PoiPut | Door::Plain => not_sent(),
        }
    }
}
