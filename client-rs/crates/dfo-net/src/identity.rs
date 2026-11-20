//! The stored identity: `accountClient.js` storedSession, keepSession, adoptIdentity and forgetSession over a
//! [`Storage`] (the page's appStorage), a [`FileStorage`] for the desktop client, and [`StoredSignIn`], the minter's
//! sign-in read off that storage as `accountTokenMinter` reads it.

use crate::account_io::{Account, SignIn};
use crate::js::stringify;
use dfo_wire::relay::law::peers::{read_armory, read_aura, read_effects, read_icon};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// `SESSION_KEY`: where a device keeps its session.
pub const SESSION_KEY: &str = "dagger.account.session";
/// `SERVICE_KEY`: a stored override of the service's address.
pub const SERVICE_KEY: &str = "dagger.account.service";

/// The fields a kept session holds, in the order `keepSession` writes them.
pub const SESSION_FIELDS: [&str; 11] = [
    "id",
    "name",
    "kind",
    "sessionId",
    "secret",
    "glyphs",
    "aura",
    "icon",
    "armory",
    "effects",
    "nameAsAt",
];

/// A string store by key, as the page's storage is read: a failure of any kind is an absent value or a `false`, never a
/// panic, as every JS read of it is wrapped in try/catch.
pub trait Storage: Send + Sync {
    /// The value kept under `key`, or None.
    fn get(&self, key: &str) -> Option<String>;
    /// Keep `value` under `key`; false when it could not be kept.
    fn set(&self, key: &str, value: &str) -> bool;
    /// Let `key` go; false when it could not be.
    fn remove(&self, key: &str) -> bool;
}

/// A store in memory (a test's Map).
#[derive(Default)]
pub struct MemStorage(std::sync::Mutex<std::collections::HashMap<String, String>>);

impl MemStorage {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }
    fn map(&self) -> std::sync::MutexGuard<'_, std::collections::HashMap<String, String>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Storage for MemStorage {
    fn get(&self, key: &str) -> Option<String> {
        self.map().get(key).cloned()
    }
    fn set(&self, key: &str, value: &str) -> bool {
        self.map().insert(key.into(), value.into());
        true
    }
    fn remove(&self, key: &str) -> bool {
        self.map().remove(key);
        true
    }
}

/// The desktop store: one file a key under a directory the caller gives, written whole through a temp file and a
/// rename, so a crash mid-write leaves the old value or the new one, never half of either.
#[derive(Debug, Clone)]
pub struct FileStorage {
    dir: PathBuf,
}

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

impl FileStorage {
    /// A store under `dir` (made on the first write).
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// The directory it keeps its files in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// A key's file: every byte but `[A-Za-z0-9_-]` and an inner `.` written `%XX`, so no key names a path.
    fn file(&self, key: &str) -> PathBuf {
        let mut name = String::with_capacity(key.len() + 5);
        for (i, b) in key.bytes().enumerate() {
            if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || (b == b'.' && i > 0) {
                name.push(b as char);
            } else {
                name.push_str(&format!("%{b:02X}"));
            }
        }
        name.push_str(".val");
        self.dir.join(name)
    }
}

impl Storage for FileStorage {
    fn get(&self, key: &str) -> Option<String> {
        std::fs::read_to_string(self.file(key)).ok()
    }

    fn set(&self, key: &str, value: &str) -> bool {
        if std::fs::create_dir_all(&self.dir).is_err() {
            return false;
        }
        let path = self.file(key);
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = self.dir.join(format!(".tmp-{}-{seq}", std::process::id()));
        // synced before the rename: a crash after it must not leave an empty session file
        let durable = || -> std::io::Result<()> {
            use std::io::Write;
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(value.as_bytes())?;
            f.sync_all()
        };
        let wrote = durable().is_ok() && std::fs::rename(&tmp, &path).is_ok();
        if !wrote {
            let _ = std::fs::remove_file(&tmp);
        }
        wrote
    }

    fn remove(&self, key: &str) -> bool {
        match std::fs::remove_file(self.file(key)) {
            Ok(()) => true,
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        }
    }
}

/// `storedSession`: the kept session when it holds a non-empty secret - a shape, not a truth (only a call says the
/// service still honours it).
pub fn stored_session(store: &dyn Storage) -> Option<Value> {
    let raw = store.get(SESSION_KEY).filter(|r| !r.is_empty())?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    v.get("secret")
        .and_then(Value::as_str)
        .is_some_and(|s| !s.is_empty())
        .then_some(v)
}

/// The stored session's secret.
pub fn stored_secret(store: &dyn Storage) -> Option<String> {
    stored_session(store).and_then(|s| s["secret"].as_str().map(str::to_string))
}

/// `keepSession`: the session's own fields kept (a field it does not hold is left out, as JSON drops `undefined`).
/// The JS throws on a `who` of null; here that is a `false`.
pub fn keep_session(store: &dyn Storage, who: &Value) -> bool {
    if who.is_null() {
        return false;
    }
    let mut out = Map::new();
    if let Some(o) = who.as_object() {
        for k in SESSION_FIELDS {
            if let Some(v) = o.get(k) {
                out.insert(k.into(), v.clone());
            }
        }
    }
    store.set(SESSION_KEY, &stringify(&Value::Object(out)))
}

/// `forgetSession`: the kept session let go, and the session's pass with it (when the page's client is given).
pub fn forget_session(store: &dyn Storage, account: Option<&Account>) -> bool {
    if let Some(a) = account {
        a.state().forget_pass();
    }
    store.remove(SESSION_KEY)
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `String(x)` of a value inside an array `join`: null and undefined are empty.
fn join_part(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Array(a) => a.iter().map(join_part).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".into(),
        Value::String(s) => s.clone(),
        x => stringify(x),
    }
}

/// `(x ?? []).join('+')`; None where the JS throws (a value with no `join`).
fn joined(v: Option<&Value>) -> Option<String> {
    match v {
        None | Some(Value::Null) => Some(String::new()),
        Some(Value::Array(a)) => Some(a.iter().map(join_part).collect::<Vec<_>>().join("+")),
        Some(_) => None,
    }
}

/// `===` between a value written here (a string, a number or null) and one read back from storage.
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(x @ (Value::Null | Value::Bool(_) | Value::String(_))), Some(y)) => x == y,
        _ => false,
    }
}

fn safe_int(v: Option<&Value>) -> Option<f64> {
    crate::js::is_safe_integer(v)
        .then(|| v.and_then(Value::as_f64))
        .flatten()
}

/// `adoptIdentity`: the identity the service issued written into the kept session it was asked under - its name and
/// kind, its glyphs less the ones taken off, the aura, icon, armory kit and effects kit it wears (one that exists, or
/// none) and a later `nameAsAt`. Never makes a session; true when it wrote one. A field the answer leaves out is left
/// as it was.
pub fn adopt_identity(store: &dyn Storage, who: &Value) -> bool {
    if who.is_null() {
        return false;
    }
    let get = |k: &str| who.as_object().and_then(|o| o.get(k));
    let Some(was) = stored_session(store) else {
        return false;
    };
    if let Some(s) = get("secret").and_then(Value::as_str) {
        if was["secret"].as_str() != Some(s) {
            return false;
        }
    }
    let mut next = was.as_object().cloned().unwrap_or_default();
    let mut moved: Vec<&str> = Vec::new();
    if let Some(n) = get("name")
        .and_then(Value::as_str)
        .filter(|n| !n.is_empty())
    {
        next.insert("name".into(), json!(n));
        moved.push("name");
    }
    if let Some(k) = get("kind")
        .and_then(Value::as_str)
        .filter(|k| *k == "guest" || *k == "linked")
    {
        next.insert("kind".into(), json!(k));
        moved.push("kind");
    }
    let off: Vec<Value> = get("glyphsOff")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if let Some(g) = get("glyphs").and_then(Value::as_array) {
        let kept: Vec<Value> = g
            .iter()
            .filter(|x| x.as_str().is_some_and(|s| utf16_len(s) <= 24) && !off.contains(x))
            .take(16)
            .cloned()
            .collect();
        next.insert("glyphs".into(), Value::Array(kept));
    }
    // each worn piece: one that exists, or none - read by the relay's own readers of a token's claim
    type Reader = fn(&Value) -> Value;
    let worn: [(&str, &str, Reader); 4] = [
        ("aura", "au", read_aura),
        ("icon", "pi", read_icon),
        ("armory", "ak", read_armory),
        ("effects", "fx", read_effects),
    ];
    for (field, claim, read) in worn {
        if let Some(v) = get(field) {
            next.insert(field.into(), read(&json!({ claim: v })));
            moved.push(field);
        }
    }
    if let Some(at) = safe_int(get("nameAsAt")).filter(|at| *at > 0.0) {
        if !safe_int(was.get("nameAsAt")).is_some_and(|w| w >= at) {
            next.insert(
                "nameAsAt".into(),
                get("nameAsAt").cloned().unwrap_or(Value::Null),
            );
            moved.push("nameAsAt");
        }
    }
    let (Some(ng), Some(wg)) = (joined(next.get("glyphs")), joined(was.get("glyphs"))) else {
        return false;
    };
    let nullish = |v: Option<&Value>| v.cloned().unwrap_or(Value::Null);
    let unchanged = |k: &str, coalesce: bool| {
        if !moved.contains(&k) {
            return true;
        }
        if coalesce {
            same(Some(&nullish(next.get(k))), Some(&nullish(was.get(k))))
        } else {
            same(next.get(k), was.get(k))
        }
    };
    let same_worn = ["aura", "icon", "armory", "effects"]
        .iter()
        .all(|k| unchanged(k, true));
    if unchanged("name", false)
        && unchanged("kind", false)
        && ng == wg
        && same_worn
        && unchanged("nameAsAt", false)
    {
        return false;
    }
    keep_session(store, &Value::Object(next))
}

/// The identity a mint's answer states (`accountTokenMinter` mintFresh's `who`), for the page's own picture of who it
/// is. A field the service did not state is left out.
pub fn issued_identity(data: &Value) -> Value {
    let get = |k: &str| data.get(k);
    let has = |k: &str| data.get(k).is_some();
    let str_or_null = |k: &str| {
        get(k)
            .filter(|v| v.is_string())
            .cloned()
            .unwrap_or(Value::Null)
    };
    let mut who = Map::new();
    for k in ["name", "kind"] {
        if let Some(v) = get(k) {
            who.insert(k.into(), v.clone());
        }
    }
    who.insert(
        "title".into(),
        get("title")
            .filter(|v| !v.is_null())
            .cloned()
            .unwrap_or(Value::Null),
    );
    who.insert(
        "ts".into(),
        get("ts")
            .filter(|v| v.is_array())
            .cloned()
            .unwrap_or(Value::Null),
    );
    who.insert(
        "glyphs".into(),
        get("glyphs")
            .filter(|v| v.is_array())
            .cloned()
            .unwrap_or(json!([])),
    );
    let level = safe_int(get("level"));
    who.insert(
        "level".into(),
        level.map_or(Value::Null, |_| {
            get("level").cloned().unwrap_or(Value::Null)
        }),
    );
    let xp = safe_int(get("xp")).filter(|x| *x >= 0.0);
    who.insert(
        "xp".into(),
        xp.map_or(Value::Null, |_| get("xp").cloned().unwrap_or(Value::Null)),
    );
    if has("guild") {
        who.insert("guild".into(), str_or_null("guild"));
    }
    if let Some(off) = get("glyphsOff").filter(|v| v.is_array()) {
        who.insert("glyphsOff".into(), off.clone());
    }
    for k in ["aura", "effects", "icon", "armory"] {
        if has(k) {
            who.insert(k.into(), str_or_null(k));
        }
    }
    if has("ribbon") {
        let r = get("ribbon").filter(|v| v.is_array()).cloned();
        who.insert("ribbon".into(), r.unwrap_or(Value::Null));
    }
    if has("house") {
        let h = get("house")
            .filter(|v| v.is_object() || v.is_array())
            .cloned();
        who.insert("house".into(), h.unwrap_or(Value::Null));
    }
    if let Some(a) = get("accountName").filter(|v| v.as_str().is_some_and(|s| !s.is_empty())) {
        who.insert("accountName".into(), a.clone());
    }
    if let Some(a) = get("nameAs").filter(|v| *v == "account" || *v == "character") {
        who.insert("nameAs".into(), a.clone());
    }
    if let Some(w) = get("nameWhy").filter(|v| v.as_str().is_some_and(|s| !s.is_empty())) {
        who.insert("nameWhy".into(), w.clone());
        if let Some(word) = get("nameWord").filter(|v| v.is_string()) {
            who.insert("nameWord".into(), word.clone());
        }
    }
    if has("conduct") {
        who.insert(
            "conduct".into(),
            json!(get("conduct") == Some(&json!(true))),
        );
    }
    if get("hidden").and_then(Value::as_f64) == Some(1.0) {
        who.insert("hidden".into(), json!(true));
    }
    Value::Object(who)
}

/// What the minter adopts on an issued token: the account's own name (the room's may be a character's) into the session
/// that asked.
pub fn adopted_of(who: &Value, secret: &str) -> Value {
    let mut a = who.as_object().cloned().unwrap_or_default();
    if let Some(n) = who.get("accountName").filter(|n| !n.is_null()) {
        a.insert("name".into(), n.clone());
    }
    a.insert("secret".into(), json!(secret));
    Value::Object(a)
}

type Named = Box<dyn Fn() -> Option<String> + Send + Sync>;
type Issued = Box<dyn Fn(&Value) + Send + Sync>;

/// The minter's sign-in as `accountTokenMinter` reads it: the kept session at each ask, the character brought online
/// (an empty name is none), an `auth` refusal forgetting the session, and an issued token's identity adopted into the
/// session that asked before the page hears it (`onIssued`).
pub struct StoredSignIn {
    store: Arc<dyn Storage>,
    account: Option<Account>,
    character: Named,
    on_issued: Option<Issued>,
}

impl StoredSignIn {
    /// A sign-in off `store`; `account` is the page's client, whose session pass goes with a forgotten session.
    pub fn new(store: Arc<dyn Storage>, account: Option<Account>, character: Named) -> Self {
        Self {
            store,
            account,
            character,
            on_issued: None,
        }
    }

    /// Who to tell when a token is issued (a panic there is the hearer's; the token still goes).
    pub fn on_issued(mut self, f: Issued) -> Self {
        self.on_issued = Some(f);
        self
    }
}

impl SignIn for StoredSignIn {
    fn secret(&self) -> Option<String> {
        stored_secret(&*self.store)
    }
    fn named(&self) -> Option<String> {
        (self.character)().filter(|n| !n.is_empty())
    }
    fn forget(&self) {
        forget_session(&*self.store, self.account.as_ref());
    }
    fn issued(&self, data: &Value, secret: &str) {
        let who = issued_identity(data);
        adopt_identity(&*self.store, &adopted_of(&who, secret));
        if let Some(f) = &self.on_issued {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&who)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_store_keeps_writes_whole_and_reads_a_failure_as_absent() {
        let dir = std::env::temp_dir().join(format!("dfo-net-identity-{}", std::process::id()));
        let fs = FileStorage::new(&dir);
        assert_eq!(fs.get(SESSION_KEY), None);
        assert!(fs.set(SESSION_KEY, "{\"secret\":\"s\"}"));
        assert!(fs.set("../escape", "x"));
        assert_eq!(fs.get(SESSION_KEY).as_deref(), Some("{\"secret\":\"s\"}"));
        assert_eq!(fs.get("../escape").as_deref(), Some("x"));
        assert!(dir.join("%2E.%2Fescape.val").exists());
        assert!(fs.remove(SESSION_KEY) && fs.remove(SESSION_KEY));
        assert_eq!(fs.get(SESSION_KEY), None);
        let names: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert!(!names
            .iter()
            .any(|n| n.to_string_lossy().starts_with(".tmp")));
        let _ = std::fs::remove_dir_all(&dir);
        // a directory that cannot be made is a write that did not happen
        let bad = FileStorage::new("/proc/no-such-dir/x");
        assert!(!bad.set("k", "v"));
    }
}
