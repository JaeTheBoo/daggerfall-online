//! The account service's HTTP routes, as the game client calls them.
//!
//! The JS doors are `call` in `src/net/accountClient.js` (GET with no body, POST with a JSON body), `realmAsk` in
//! `src/systems/realmSaves.js` and `ask` in `src/systems/cloudSaves.js` (which also send raw save bytes with PUT and
//! remove a slot with DELETE), and `put` in `src/poi/poiService.js`. Each sends the session secret only in
//! `authorization: Bearer <secret>`, never in a URL.
//!
//! [`ROUTES`] names every route; `conformance/account.fixture.mjs` records each one off the real service run offline
//! and writes `conformance/fixtures/account/routes.json`, which the tests below hold this module to. The core routes
//! have typed request and answer bodies here; the rest are `serde_json::Value` until a client needs them.

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

mod routes;
pub use routes::ROUTES;

// ── LIMITS, as the JS names them ─────────────────────────────────────

/// The shortest password the service takes (`PASSWORD_MIN_LEN`, src/net/accountClient.js:96).
pub const PASSWORD_MIN_LEN: usize = 8;
/// The longest password the service takes (`PASSWORD_MAX_LEN`, src/net/accountClient.js:97).
pub const PASSWORD_MAX_LEN: usize = 200;
/// The longest handle (`HANDLE_MAX_LEN`, src/net/accountClient.js:98). Its shape is [`handle_shape_ok`].
pub const HANDLE_MAX_LEN: usize = 24;
/// Where a device keeps its session (`SESSION_KEY`, src/net/accountClient.js:106).
pub const SESSION_KEY: &str = "dagger.account.session";
/// How long a minted identity token may open a new room (`TOKEN_REUSE_MS`, src/net/accountClient.js:1626).
pub const TOKEN_REUSE_MS: u64 = 60_000;
/// How long a token is reused while the service is failing (`TOKEN_STRETCH_MS`, src/net/accountClient.js:1632).
pub const TOKEN_STRETCH_MS: u64 = 240_000;
/// The first hold after a failed mint (`MINT_COOL_MS`, src/net/accountClient.js:1642).
pub const MINT_COOL_MS: u64 = 2_000;
/// The longest hold after failed mints (`MINT_COOL_MAX_MS`, src/net/accountClient.js:1643).
pub const MINT_COOL_MAX_MS: u64 = 60_000;
/// The shortest sign-in line wait (`MINT_LINE_WAIT_MIN_MS`, src/net/accountClient.js:1654).
pub const MINT_LINE_WAIT_MIN_MS: u64 = 1_000;
/// The longest sign-in line wait (`MINT_LINE_WAIT_MAX_MS`, src/net/accountClient.js:1655).
pub const MINT_LINE_WAIT_MAX_MS: u64 = 30_000;
/// How long an act waits for its answer (`ACCOUNT_ACT_WAIT_MS`, src/net/accountClient.js:2442).
pub const ACCOUNT_ACT_WAIT_MS: u64 = 15_000;
/// How long a decor list waits for its answer (`DECOR_LIST_WAIT_MS`, src/net/accountClient.js:2357).
pub const DECOR_LIST_WAIT_MS: u64 = 10_000;
/// How long a held read waits before it is answered `server` 503 (`BUSY_HOLD_MS`, src/net/busyLaw.js:73).
pub const BUSY_HOLD_MS: u64 = 250;
/// The most guild keeps a refusal carries (`keeps.slice(0, 16)`, src/net/accountClient.js:1318).
pub const KEEPS_MAX: usize = 16;
/// The longest ban reason kept, in UTF-16 units (`reason.slice(0, 200)`, src/net/accountClient.js:1341).
pub const BAN_REASON_MAX: usize = 200;
/// The longest letter subject (`LETTER_SUBJECT_MAX`, src/net/letterLaw.js:43).
pub const LETTER_SUBJECT_MAX: usize = 60;
/// The longest letter body (`LETTER_BODY_MAX`, src/net/letterLaw.js:47).
pub const LETTER_BODY_MAX: usize = 800;
/// The most lines in a letter body (`LETTER_LINES_MAX`, src/net/letterLaw.js:50).
pub const LETTER_LINES_MAX: usize = 40;

// ── HEADERS ──────────────────────────────────────────────────────────

/// The credential header: `authorization: Bearer <session secret>` (src/net/accountClient.js:1233).
pub const AUTHORIZATION_HEADER: &str = "authorization";
/// The D1 bookmark a read carries and its answer returns (src/net/accountClient.js:1247).
pub const D1_BOOKMARK_HEADER: &str = "x-d1-bookmark";
/// The session's signed pass, sent back on the secret it was minted for (`SESSION_PASS_HEADER`,
/// src/net/sessionPassLaw.js:7).
pub const SESSION_PASS_HEADER: &str = "x-session-pass";
/// A realm checkpoint's lease (src/systems/realmSaves.js:209).
pub const REALM_LEASE_HEADER: &str = "x-realm-lease";
/// A realm checkpoint's sequence, sent and answered (src/systems/realmSaves.js:209).
pub const REALM_SEQ_HEADER: &str = "x-realm-seq";
/// A realm checkpoint's character tile, JSON with every non-ASCII character escaped (src/systems/realmSaves.js:209).
pub const REALM_SUMMARY_HEADER: &str = "x-realm-summary";

/// The reads that carry the page's D1 bookmark, by path and method (`D1_BOOKMARK_READS`,
/// src/net/accountClient.js:1106). Every other call forgets the bookmark before it is sent and once it is answered.
pub const D1_BOOKMARK_READS: &[(&str, Method)] = &[
    ("/v1/auth/token", Method::Post),
    ("/v1/heartbeat", Method::Post),
    ("/v1/account", Method::Get),
    ("/v1/realm", Method::Get),
    ("/v1/prof/state", Method::Post),
    ("/v1/prof/motherlodes", Method::Post),
    ("/v1/homes/town", Method::Post),
    ("/v1/homes/mine", Method::Post),
    ("/v1/homes/rooms", Method::Post),
    ("/v1/homes/decor", Method::Post),
    ("/v1/prof/pixels", Method::Post),
    ("/v1/market/vendors", Method::Post),
    ("/v1/marks/balance", Method::Post),
    ("/v1/guilds/invites", Method::Post),
    ("/v1/realm/lineages", Method::Post),
    ("/v1/realm/unions", Method::Post),
    ("/v1/saves", Method::Get),
    ("/v1/arena/board", Method::Post),
    ("/v1/festival/town", Method::Post),
    ("/v1/hunt/state", Method::Post),
    ("/v1/prof/ground", Method::Post),
];

/// Whether a handle has the shape the service accepts: a letter, then 2 to 23 characters that are not whitespace
/// (`HANDLE_RE`, src/net/handleShape.js:66). The service still runs its name filter and its unique index.
pub fn handle_shape_ok(handle: &str) -> bool {
    let mut chars = handle.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    let rest: Vec<char> = chars.collect();
    // JS `\s` is its whitespace set; `[^\s]` counts UTF-16 units, so a character past U+FFFF counts twice
    let units: usize = rest.iter().map(|c| c.len_utf16()).sum();
    first_ok && (2..=23).contains(&units) && !rest.iter().any(|&c| js_whitespace(c))
}

// ── THE ROUTE TABLE ──────────────────────────────────────────────────

/// An HTTP method the client uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Method {
    /// `call` with no body; the save and POI reads.
    Get,
    /// `call` with a JSON body.
    Post,
    /// A save's card or bytes, a POI draft, shelf entry or asset.
    Put,
    /// A cloud save slot removed.
    Delete,
}

/// What credential a route takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Auth {
    /// The client sends none (the Discord sign-in, a guild logo's picture).
    None,
    /// The service answers 401 `auth` without a session.
    Bearer,
    /// The service needs none, but the client sends its session when it has one.
    BearerOptional,
}

/// One route: its name (the JS function that calls it), method, path (`:name` for a path segment) and credential.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    /// The JS caller, e.g. `register` or `accountMarket.read`.
    pub name: &'static str,
    /// The HTTP method.
    pub method: Method,
    /// The path, e.g. `/v1/realm/:id/data`.
    pub path: &'static str,
    /// The credential it takes.
    pub auth: Auth,
}

/// The route named `name`, if there is one.
pub fn route(name: &str) -> Option<&'static Route> {
    ROUTES.iter().find(|r| r.name == name)
}

// ── THE REFUSAL ENVELOPE ─────────────────────────────────────────────

/// A refusal as `call` answers it for a non-2xx response (src/net/accountClient.js:1316). Each optional field is set
/// only when the body's value passes the JS type check; `ok` is always false.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refusal {
    /// Always false.
    pub ok: bool,
    /// The service's word, or `server` when the body names none.
    pub error: String,
    /// Why, in the service's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// A realm record's sequence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq: Option<i64>,
    /// When a refused act may come again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<i64>,
    /// The card a short deck lacks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<String>,
    /// The sign-in line's place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i64>,
    /// The sign-in line's wait, ms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<i64>,
    /// What holds a guild that would go: strings only, at most [`KEEPS_MAX`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keeps: Option<Vec<String>>,
    /// A festival refusal's cake count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cakes: Option<i64>,
    /// A festival refusal's bowl count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bowls: Option<i64>,
    /// A station's refused work: the service's signed word, which gives the fee back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rs: Option<String>,
    /// A `banned` refusal's end (seconds), when it is a positive safe integer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
    /// A `banned` refusal's reason, trimmed and cut to [`BAN_REASON_MAX`] UTF-16 units; only with `until`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The HTTP status.
    pub status: u16,
}

/// The largest integer JS holds exactly (`Number.MAX_SAFE_INTEGER`).
pub const MAX_SAFE_INTEGER: i64 = (1 << 53) - 1;

/// `Number.isSafeInteger(v) ? v : None`, for a JSON value as JS parses it (`1.0` is the integer 1).
fn safe_int(v: Option<&Value>) -> Option<i64> {
    let n = v?.as_number()?;
    let i = if let Some(i) = n.as_i64() {
        i
    } else {
        let f = n.as_f64()?;
        if f.fract() != 0.0 || f.abs() > MAX_SAFE_INTEGER as f64 {
            return None;
        }
        f as i64
    };
    (i.unsigned_abs() <= MAX_SAFE_INTEGER as u64).then_some(i)
}

fn string(v: Option<&Value>) -> Option<String> {
    v?.as_str().map(str::to_owned)
}

use crate::gs::js::js_space as js_whitespace;

/// The first `max` UTF-16 units of `s`. A pair that would be split is left out whole: JS keeps its lone first half,
/// which a Rust string cannot hold.
fn utf16_prefix(s: &str, max: usize) -> String {
    let mut units = 0;
    s.chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= max
        })
        .collect()
}

/// The refusal `call` builds from a non-2xx `status` and its parsed body (`Value::Null` when the body was not JSON),
/// by `call`'s own rules (src/net/accountClient.js:1316 and `heardBan`, :1339).
pub fn refusal_of(status: u16, body: &Value) -> Refusal {
    let get = |k: &str| body.get(k);
    let error = string(get("error")).unwrap_or_else(|| "server".to_owned());
    let (until, reason) = if error == "banned" {
        match safe_int(get("until")).filter(|&u| u > 0) {
            Some(u) => {
                let reason = get("reason")
                    .and_then(Value::as_str)
                    .map(|r| r.trim_matches(js_whitespace))
                    .filter(|r| !r.is_empty())
                    .map(|r| utf16_prefix(r, BAN_REASON_MAX));
                (Some(u), reason)
            }
            None => (None, None),
        }
    } else {
        (None, None)
    };
    Refusal {
        ok: false,
        error,
        why: string(get("why")),
        seq: safe_int(get("seq")),
        at: safe_int(get("at")),
        card: string(get("card")),
        position: safe_int(get("position")),
        wait: safe_int(get("wait")),
        keeps: get("keeps").and_then(Value::as_array).map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .take(KEEPS_MAX)
                .map(str::to_owned)
                .collect()
        }),
        cakes: safe_int(get("cakes")),
        bowls: safe_int(get("bowls")),
        rs: string(get("rs")),
        until,
        reason,
        status,
    }
}

// ── A FIELD THAT MAY BE ABSENT, AND NULL WHEN PRESENT ────────────────

/// Reads a present field as `Some`, null included, so an absent field and a null one round-trip apart.
fn present<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}

// ── AUTH ─────────────────────────────────────────────────────────────

/// `POST /v1/auth/guest` (`openGuest`, src/net/accountClient.js:1361).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuestRequest {
    /// The device's label, or null.
    pub label: Option<String>,
    /// The Terms of Service version ticked; the service opens no row without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<String>,
    /// The Privacy Policy version ticked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub privacy: Option<String>,
}

/// A new session: a guest's, or a sign-in's (`/v1/auth/guest`, `/v1/auth/login`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionAnswer {
    /// The account's id.
    pub id: String,
    /// The name the service issues.
    pub name: String,
    /// `guest` or `linked`.
    pub kind: String,
    /// The session's id (shown in the device list).
    pub session_id: String,
    /// The session secret: kept on the device, sent only as the bearer.
    pub secret: String,
}

/// `POST /v1/auth/register` (`register`, src/net/accountClient.js:1377): a handle and password on this session's guest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegisterRequest {
    /// The character the session's door reads its seat and its grave by (index.js `doorReads`), when one is named.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub character: Option<Value>,
    /// The handle; see [`handle_shape_ok`].
    pub handle: String,
    /// The password, [`PASSWORD_MIN_LEN`] to [`PASSWORD_MAX_LEN`].
    pub password: String,
    /// The Terms of Service version ticked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<String>,
    /// The Privacy Policy version ticked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub privacy: Option<String>,
    /// This build asks for a set of recovery codes.
    pub set: bool,
}

/// The register answer: the recovery codes, readable once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterAnswer {
    /// The set of recovery codes (a service from before the set answers `recoveryCode`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery_codes: Option<Vec<String>>,
    /// The single recovery code of an older service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery_code: Option<String>,
    /// The handle as stored.
    pub handle: String,
}

/// `POST /v1/auth/login` (`login`, src/net/accountClient.js:1380). Answers a [`SessionAnswer`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    /// The handle.
    pub handle: String,
    /// The password.
    pub password: String,
    /// The device's label, or null.
    pub label: Option<String>,
}

/// `POST /v1/auth/recover` (`recover`, src/net/accountClient.js:1386): a recovery code spent for a new password.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoverRequest {
    /// The handle.
    pub handle: String,
    /// One recovery code.
    pub code: String,
    /// The new password.
    pub password: String,
    /// This build asks for a set of recovery codes.
    pub set: bool,
}

/// The recover answer: a new session, and every other device signed out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoverAnswer {
    /// The account's id.
    pub id: String,
    /// The name the service issues.
    pub name: String,
    /// How many codes of the set are left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codes_left: Option<i64>,
    /// A fresh set, when the code spent was a single one or the set's last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery_codes: Option<Vec<String>>,
    /// The handle.
    pub handle: String,
    /// The new session's id.
    pub session_id: String,
    /// The new session secret.
    pub secret: String,
}

/// `POST /v1/auth/logout` (`logout`, src/net/accountClient.js:1407): this device, or every device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogoutRequest {
    /// The character the session's door reads its seat and its grave by (index.js `doorReads`), when one is named.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub character: Option<Value>,
    /// Every device, not only this one.
    pub all: bool,
}

/// The logout answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogoutAnswer {
    /// How many sessions were closed.
    pub revoked: i64,
    /// `this` or `all`.
    pub scope: String,
}

/// `POST /v1/account/password` (`changePassword`, src/net/accountClient.js:1396). Answers [`OkAnswer`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PasswordRequest {
    /// The character the session's door reads its seat and its grave by (index.js `doorReads`), when one is named.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub character: Option<Value>,
    /// The current password, asked even inside a live session.
    pub old_password: String,
    /// The new password.
    pub password: String,
}

/// `{ ok }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OkAnswer {
    /// True.
    pub ok: bool,
}

/// `POST /v1/account/email` (`setEmail`, src/net/accountClient.js:1404): an address, or null to take it off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmailRequest {
    /// The character the session's door reads its seat and its grave by (index.js `doorReads`), when one is named.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub character: Option<Value>,
    /// The address, or null.
    pub email: Option<String>,
}

/// The email answer: the address now held.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailAnswer {
    /// The address, or null.
    pub email: Option<String>,
}

// ── THE ACCOUNT AND ITS TOKEN ────────────────────────────────────────

/// `GET /v1/account` (`readAccount`, src/net/accountClient.js:1390): the account card. The wardrobe, shop, pass and
/// Aurum parts are kept as JSON until a client reads them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountRead {
    /// The account.
    pub account: Account,
    /// Titles, glyphs, auras and the rest worn and held.
    pub wardrobe: Value,
    /// The signed-in devices.
    pub devices: Vec<Device>,
    /// The Patreon link.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub patreon: Option<Value>,
    /// The storefront.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub shop: Option<Value>,
    /// The battle pass.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub pass: Option<Value>,
    /// The Aurum card.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub aurum: Option<Value>,
}

/// The account view (server-account/src/accounts.js `accountView`, with the route's tallies).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    /// The account's id.
    pub id: String,
    /// The display name.
    pub name: String,
    /// `guest` or `linked`.
    pub kind: String,
    /// The handle, null for a guest.
    pub handle: Option<String>,
    /// The guest name the row was made with.
    pub guest_name: String,
    /// When the row was made (seconds).
    pub created_at: i64,
    /// When it was registered (seconds), null for a guest.
    pub registered_at: Option<i64>,
    /// Seconds played, by the service's clock.
    pub played_s: i64,
    /// Whether chat is muted now.
    pub muted: bool,
    /// Which name the room reads: `account` or `character`.
    pub name_as: String,
    /// Recovery codes still open, null for a guest.
    pub recovery_left: Option<i64>,
    /// The duelling record, and each game's tallies, as the route adds them.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub duels: Option<Value>,
    /// The gates closed.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub gates: Option<Value>,
    /// The raids defended.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub raids: Option<Value>,
    /// The serpents slain.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub serpents: Option<Value>,
    /// The dragons slain and tamed.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub dragons: Option<Value>,
    /// The super dungeons broken.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub sds: Option<Value>,
    /// The stars held.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub stars: Option<Value>,
    /// The voyages sailed.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub ketch: Option<Value>,
    /// The Renown tracks.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub renown: Option<Value>,
    /// The Marks held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marks: Option<i64>,
}

/// A signed-in device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// The session's id.
    pub session_id: String,
    /// The device's label, or null.
    pub label: Option<String>,
    /// When it signed in (seconds).
    pub created_at: i64,
    /// When it was last seen (seconds).
    pub last_seen: i64,
}

/// `POST /v1/auth/token` (`mintIdentity`, src/net/accountClient.js:1501; `mintHomeToken`, src/systems/realmHome.js:118):
/// a signed word the relay checks, for one connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenRequest {
    /// The realm character brought online.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
    /// This build knows the guild's channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild: Option<bool>,
    /// A token for the character's home (signed at rest).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home: Option<bool>,
}

/// The token answer: the token and what the service signed into it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenAnswer {
    /// The signed token.
    pub token: String,
    /// The name the room reads.
    pub name: String,
    /// The account's own name.
    pub account_name: String,
    /// `account` or `character`.
    pub name_as: String,
    /// `guest` or `linked`.
    pub kind: String,
    /// The title worn, or null.
    pub title: Option<String>,
    /// The glyphs shown.
    pub glyphs: Vec<String>,
    /// When a mute ends (seconds), 0 for none.
    pub muted_until: i64,
    /// When a freeze ends (seconds), 0 for none.
    pub frozen_until: i64,
    /// Whether the code of conduct is agreed.
    pub conduct: bool,
    /// The named character's level, or null.
    pub level: Option<i64>,
    /// The named character's experience, or null.
    pub xp: Option<i64>,
    /// The character's guild, or null.
    pub guild: Value,
    /// The aura worn, or null.
    pub aura: Option<String>,
    /// The profile icon worn, or null.
    pub icon: Option<String>,
    /// The Aura Armory kit worn, or null.
    pub armory: Value,
    /// The effects kit worn, or null.
    pub effects: Value,
    /// The arena ribbon, or null.
    pub ribbon: Value,
    /// The character's house, or null.
    pub house: Value,
    /// When the token expires (seconds).
    pub expires_at: i64,
}

// ── REALM CHARACTERS ─────────────────────────────────────────────────

/// `GET /v1/realm` (`realmList`, src/systems/realmSaves.js:128): every realm character, the one played last first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealmList {
    /// The characters.
    pub characters: Vec<RealmCharacter>,
    /// The most an account may hold.
    pub max: i64,
}

/// One realm character's row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RealmCharacter {
    /// The character's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The tile the menu shows (level, class, race...).
    pub summary: Value,
    /// The record's sequence.
    pub seq: i64,
    /// The save's size.
    pub bytes: i64,
    /// Whether a tab holds its lease.
    pub playing: bool,
    /// Whether it came in through customs.
    pub customs: bool,
    /// When it was born (seconds).
    pub created_at: i64,
    /// When it was last saved (seconds).
    pub updated_at: i64,
    /// Its Project Legacy line, or null.
    pub lineage: Option<String>,
    /// Its person in the line, or null.
    pub person: Option<i64>,
    /// Its house, or null.
    pub house: Value,
}

/// `POST /v1/realm/create` (`realmCreate`, src/systems/realmSaves.js:134): a character born online.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealmCreateRequest {
    /// The character the session's door reads its seat and its grave by (index.js `doorReads`), when one is named.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub character: Option<Value>,
    /// The character's name.
    pub name: String,
    /// The tile, or null.
    pub summary: Value,
    /// Born into this Project Legacy line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineage: Option<String>,
    /// As this living member of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<i64>,
}

/// A lease on a realm character (`/v1/realm/create`, `/v1/realm/join`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealmLease {
    /// The character's id.
    pub id: String,
    /// The lease every write names.
    pub lease: String,
    /// The record's sequence.
    pub seq: i64,
    /// The save's size (a join's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<i64>,
    /// Where it came from (a join's), or null.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub origin: Option<Value>,
    /// The service opens a gzip-packed save.
    pub gzip: bool,
}

/// `POST /v1/realm/join`, `/v1/realm/delete`, `/v1/realm/undo`, `/v1/realm/lineage/remove`: one character by id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealmIdRequest {
    /// The character the session's door reads its seat and its grave by (index.js `doorReads`), when one is named.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub character: Option<Value>,
    /// The character (or line) id.
    pub id: String,
}

/// `POST /v1/realm/leave` (`realmLeave`, src/systems/realmSaves.js:175): the lease given up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealmLeaveRequest {
    /// The character the session's door reads its seat and its grave by (index.js `doorReads`), when one is named.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub character: Option<Value>,
    /// The character's id.
    pub id: String,
    /// The lease.
    pub lease: String,
}

/// The leave answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RealmLeaveAnswer {
    /// True.
    pub ok: bool,
    /// Whether the lease was held and is now let go.
    pub released: bool,
}

/// `PUT /v1/realm/:id/data` (`realmPut`, src/systems/realmSaves.js:206): a checkpoint's answer. The request is the
/// save's bytes with [`REALM_LEASE_HEADER`], [`REALM_SEQ_HEADER`] and [`REALM_SUMMARY_HEADER`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RealmPutAnswer {
    /// True.
    pub ok: bool,
    /// The record's sequence now.
    pub seq: i64,
    /// A trade held against the record, or null.
    pub trade_held: Value,
    /// The ledger keys of the pieces found locked.
    pub locked: Vec<String>,
}

/// `POST /v1/realm/lineages` (`realmLineages`, src/systems/realmSaves.js:137): the account's Project Legacy lines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealmLineages {
    /// The lines.
    pub lineages: Vec<Value>,
}

/// `POST /v1/realm/unions` (`realmUnions`, src/systems/realmSaves.js:167): every union of the account's characters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealmUnions {
    /// The unions.
    pub unions: Vec<Value>,
}

/// An empty JSON object, the body of a POST read (`{}`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

/// A POST read's body that names only the character the session's door reads (`{}` or `{ character }`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoorRead {
    /// The character the session's door reads its seat and its grave by (index.js `doorReads`), when one is named.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub character: Option<Value>,
}

// ── CLOUD SAVES ──────────────────────────────────────────────────────

/// `GET /v1/saves` (`cloudList`, src/systems/cloudSaves.js:197): every slot the cloud holds, newest first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CloudList {
    /// The slots' cards.
    pub saves: Vec<CloudCard>,
}

/// A cloud slot's card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudCard {
    /// The character's id.
    pub character_id: String,
    /// The save's name.
    pub save_name: String,
    /// The character's name, or null.
    pub character_name: Option<String>,
    /// The game time of the save, or null.
    pub game_time: Option<i64>,
    /// The real time of the save, or null.
    pub real_time: Option<i64>,
    /// The build that wrote it, or null.
    pub dfu_version: Option<String>,
    /// The save format, or null.
    pub save_version: Option<i64>,
    /// The data's size.
    pub bytes: i64,
    /// The screenshot's size.
    pub shot_bytes: i64,
    /// When the slot was made (seconds).
    pub created_at: i64,
    /// When it was last written (seconds).
    pub updated_at: i64,
}

/// `PUT /v1/saves/:character/:name` (`pushSlot`, src/systems/cloudSaves.js:243): a slot's card, which makes the slot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SlotCardRequest {
    /// The character's name, or null.
    pub character_name: Option<String>,
    /// The game time, or null.
    pub game_time: Option<i64>,
    /// The real time, or null.
    pub real_time: Option<i64>,
    /// The build, or null.
    pub dfu_version: Option<String>,
    /// The save format, or null.
    pub save_version: Option<i64>,
}

/// The card's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotCardAnswer {
    /// True.
    pub ok: bool,
    /// Whether the slot is new.
    pub created: bool,
}

// ── MAIL ─────────────────────────────────────────────────────────────

/// `GET /v1/mail/inbox` (`inboxCall`, src/net/mail.js:52): the box, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inbox {
    /// The letters' heads.
    pub letters: Vec<LetterHead>,
    /// How many are unread.
    pub unread: i64,
    /// The most the box holds.
    pub max: i64,
}

/// A letter's head.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LetterHead {
    /// The letter's id.
    pub id: String,
    /// Who sent it.
    pub from: String,
    /// Their title, or null.
    pub title: Option<String>,
    /// Their glyphs.
    pub glyphs: Vec<String>,
    /// The subject.
    pub subject: String,
    /// When it was sent (seconds).
    pub sent_at: i64,
    /// Whether it was opened.
    pub read: bool,
}

/// `POST /v1/mail/send` (`sendCall`, src/net/mail.js:57).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SendLetterRequest {
    /// The character the session's door reads its seat and its grave by (index.js `doorReads`), when one is named.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub character: Option<Value>,
    /// The reader's handle (or the name a friend's account is read by).
    pub to: String,
    /// A friend's account id, sent beside `to`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_account: Option<String>,
    /// The subject, at most [`LETTER_SUBJECT_MAX`].
    pub subject: String,
    /// The words, at most [`LETTER_BODY_MAX`] and [`LETTER_LINES_MAX`] lines.
    pub body: String,
}

/// The send answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendLetterAnswer {
    /// True.
    pub ok: bool,
    /// The letter's id.
    pub id: String,
    /// The reader's name as they spell it.
    pub to: String,
}

/// `POST /v1/mail/read` and `/v1/mail/delete` (`readCall`, `deleteCall`, src/net/mail.js:59 and :61).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LetterIdRequest {
    /// The character the session's door reads its seat and its grave by (index.js `doorReads`), when one is named.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub character: Option<Value>,
    /// The letter's id.
    pub id: String,
}

/// The read answer: the whole letter, now read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadLetterAnswer {
    /// The letter.
    pub letter: Letter,
}

/// A whole letter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Letter {
    /// The letter's id.
    pub id: String,
    /// Who sent it.
    pub from: String,
    /// Their title, or null.
    pub title: Option<String>,
    /// Their glyphs.
    pub glyphs: Vec<String>,
    /// The subject.
    pub subject: String,
    /// The words.
    pub body: String,
    /// When it was sent (seconds).
    pub sent_at: i64,
    /// When it was first opened (seconds), or null.
    pub read_at: Option<i64>,
}

/// The delete answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteLetterAnswer {
    /// True.
    pub ok: bool,
    /// The letter's id.
    pub id: String,
}

// ── MARKET AND MARKS READS ───────────────────────────────────────────

/// `POST /v1/market/read` (`accountMarket.read`, src/net/accountClient.js:2664). The JS hands its caller's request
/// through whole, so the view's own fields (page, sort, family...) ride in `extra`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarketReadRequest {
    /// The realm character reading.
    pub character: String,
    /// The region (0..70).
    pub region: i64,
    /// `materials`, `crafted`, `auctions` or `goods`.
    pub view: String,
    /// The view's other fields, as the caller passed them.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `POST /v1/market/vendors` (`accountMarket.vendors`, src/net/accountClient.js:2674): a region's traders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketVendorsRequest {
    /// The region (0..70).
    pub region: i64,
    /// The character asking, for each house's door.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
}

/// The vendors answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarketVendors {
    /// True.
    pub ok: bool,
    /// The region.
    pub region: i64,
    /// The patrons' wares.
    pub patrons: Vec<Value>,
    /// The traders.
    pub rows: Vec<Value>,
}

/// `POST /v1/marks/balance` (`accountMarks.balance`, src/net/accountClient.js:2460): the Marks held and today's counts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarksBalance {
    /// The Marks held.
    pub balance: i64,
    /// Today's earned and spent counts against their bounds.
    pub today: Value,
    /// The bank's rate.
    pub bank: Value,
}

#[cfg(test)]
mod tests;
