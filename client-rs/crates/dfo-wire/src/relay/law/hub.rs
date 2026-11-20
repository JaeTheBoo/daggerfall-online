//! The hub family of the wire's laws, ported from the JS one function at a time (see law/mod.rs): the social hub, the
//! party, the travellers, the homes and yards, the staff's tools and the receipts a hub frame carries.

use super::num;
use crate::relay::{js_len, limits as lim};
use serde_json::{json, Map, Value};

type Obj = Map<String, Value>;

// ---------------------------------------------------------------- JS value semantics

/// `v?.[k]`: a key of an object; nothing for any other value.
fn at<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v?.as_object()?.get(k)
}

/// `v == null`: absent or null.
fn nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

/// JS truthiness of a JSON value.
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `v && typeof v === 'object' && !Array.isArray(v)`.
fn obj(v: Option<&Value>) -> Option<&Obj> {
    v?.as_object()
}

/// `typeof v === 'number'` (JSON holds no NaN or Infinity, so every number is finite).
fn numf(v: Option<&Value>) -> Option<f64> {
    v?.as_f64()
}

/// `Number.isInteger(v)`.
fn is_int(v: Option<&Value>) -> Option<f64> {
    numf(v).filter(|f| f.fract() == 0.0)
}

const SAFE_MAX: f64 = 9_007_199_254_740_991.0;

/// `Number.isSafeInteger(v)`.
fn safe(v: Option<&Value>) -> Option<f64> {
    is_int(v).filter(|f| f.abs() <= SAFE_MAX)
}

/// An integer in `lo..=hi` (bounds within the safe range, so `isInteger` and `isSafeInteger` agree).
fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    is_int(v).is_some_and(|f| f >= lo && f <= hi)
}

/// `v === x` for a number `x`.
fn is(v: Option<&Value>, x: f64) -> bool {
    numf(v) == Some(x)
}

/// A number not below zero.
fn nonneg(v: Option<&Value>) -> Option<f64> {
    numf(v).filter(|f| *f >= 0.0)
}

fn st(v: Option<&Value>) -> Option<&str> {
    v?.as_str()
}

/// `Math.round`: halves round up, toward positive infinity.
fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// The value copied (`undefined` reads null).
fn cv(v: Option<&Value>) -> Value {
    v.cloned().unwrap_or(Value::Null)
}

/// `bit(v)`: 1 for exactly 1, else 0.
fn bit(v: Option<&Value>) -> Value {
    num(if is(v, 1.0) { 1.0 } else { 0.0 })
}

/// JavaScript's `Number.prototype.toString()` for a finite number.
fn js_num(f: f64) -> String {
    if f == 0.0 {
        return "0".into();
    }
    if f.fract() == 0.0 && f.abs() < 1e21 {
        return format!("{f:.0}");
    }
    if f.abs() >= 1e21 || f.abs() < 1e-6 {
        let s = format!("{f:e}");
        if let Some((m, e)) = s.split_once('e') {
            return if e.starts_with('-') {
                format!("{m}e{e}")
            } else {
                format!("{m}e+{e}")
            };
        }
    }
    format!("{f}")
}

/// `String(v)`.
fn js_str(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.as_f64().map(js_num).unwrap_or_default(),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() {
                    String::new()
                } else {
                    js_str(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `String(v ?? '')`.
fn coerce(v: Option<&Value>) -> String {
    if nullish(v) {
        String::new()
    } else {
        v.map(js_str).unwrap_or_default()
    }
}

/// The whitespace `String.prototype.trim` strips.
fn js_ws(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(js_ws)
}

/// `s.slice(0, n)` in UTF-16 units (a cut surrogate pair reads as U+FFFD).
fn js_slice(s: &str, n: usize) -> String {
    if js_len(s) <= n {
        return s.to_string();
    }
    String::from_utf16_lossy(&s.encode_utf16().take(n).collect::<Vec<u16>>())
}

/// Every number in a value as JSON reads back what `JSON.stringify` writes of it.
fn norm(v: Value) -> Value {
    match v {
        Value::Number(n) => n.as_f64().map_or(Value::Null, num),
        Value::Array(a) => Value::Array(a.into_iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, x)| (k, norm(x))).collect()),
        x => x,
    }
}

// ---------------------------------------------------------------- the patterns (each regex's own matcher)

fn digit(c: u8) -> bool {
    c.is_ascii_digit()
}
fn nonzero(c: u8) -> bool {
    (b'1'..=b'9').contains(&c)
}
fn hex(c: u8) -> bool {
    c.is_ascii_digit() || (b'a'..=b'f').contains(&c)
}
fn word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}
fn id_char(c: u8) -> bool {
    word(c) || c == b'-'
}

/// Every unit of `s` (ASCII classes only, so bytes are units) in the class, `min..=max` of them.
fn all(s: &str, min: usize, max: usize, p: impl Fn(u8) -> bool) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(p)
}

/// A cursor over a string for the anchored patterns: every class is ASCII and every digit run ends at a non-digit, so
/// greedy runs never need to give back.
#[derive(Clone, Copy)]
struct Cur<'a>(&'a [u8]);

impl<'a> Cur<'a> {
    fn new(s: &'a str) -> Self {
        Cur(s.as_bytes())
    }
    fn lit(&mut self, l: &str) -> bool {
        match self.0.strip_prefix(l.as_bytes()) {
            Some(rest) => {
                self.0 = rest;
                true
            }
            None => false,
        }
    }
    fn take(&mut self, min: usize, max: usize, p: impl Fn(u8) -> bool) -> Option<&'a [u8]> {
        let n = self.0.iter().take(max).take_while(|c| p(**c)).count();
        if n < min {
            return None;
        }
        let (got, rest) = self.0.split_at(n);
        self.0 = rest;
        Some(got)
    }
    fn run(&mut self, min: usize, max: usize, p: impl Fn(u8) -> bool) -> bool {
        self.take(min, max, p).is_some()
    }
    /// `[1-9]\d{0,max}`.
    fn whole(&mut self, max: usize) -> Option<u64> {
        let (start, mut c) = (self.0, *self);
        c.take(1, 1, nonzero)?;
        c.take(0, max, digit)?;
        *self = c;
        start.get(..start.len() - c.0.len()).map(value)
    }
    /// `(0|[1-9]\d{0,max})`.
    fn zero_or_whole(&mut self, max: usize) -> Option<u64> {
        if self.lit("0") {
            Some(0)
        } else {
            self.whole(max)
        }
    }
    fn end(&self) -> bool {
        self.0.is_empty()
    }
}

/// The number a run of ASCII digits spells.
fn value(d: &[u8]) -> u64 {
    d.iter().fold(0u64, |a, c| {
        a.saturating_mul(10).saturating_add(u64::from(c - b'0'))
    })
}

/// wire.js `ID_RE` (identityToken.js's own): `^[A-Za-z0-9_-]{4,40}$`.
fn id_re(s: &str) -> bool {
    all(s, 4, 40, id_char)
}

/// wire.js `idOf`.
fn id_of(v: Option<&Value>) -> Option<&str> {
    st(v).filter(|s| id_re(s))
}

/// `\.i[0-9a-f]{16}\.[0-9a-f]{8}` (instanceRoom.js INSTANCE_TAG_SOURCE).
fn instance_tag(c: &mut Cur) -> bool {
    c.lit(".i") && c.run(16, 16, hex) && c.lit(".") && c.run(8, 8, hex)
}

/// wire.js `isWorldRoom`'s pattern.
fn world_room(s: &str) -> bool {
    let mut c = Cur::new(s);
    if c.lit("dungeon:m") {
        if c.whole(9).is_none() {
            return false;
        }
        let mut b = c;
        if instance_tag(&mut b) && b.end() {
            return true;
        }
        let _ = c.lit(".m") || c.lit(".s");
        if c.lit(".c") && c.whole(2).is_none() {
            return false;
        }
        return c.end();
    }
    c.lit("interior:m")
        && c.whole(9).is_some()
        && c.lit(".")
        && c.whole(7).is_some()
        && (c.end() || (instance_tag(&mut c) && c.end()))
}

/// wire.js `isCellRoom`'s pattern: `^world:-?\d{1,3},-?\d{1,3}$`.
fn cell_room(s: &str) -> bool {
    let mut c = Cur::new(s);
    c.lit("world:")
        && {
            c.lit("-");
            c.run(1, 3, digit)
        }
        && c.lit(",")
        && {
            c.lit("-");
            c.run(1, 3, digit)
        }
        && c.end()
}

/// instanceRoom.js `isInstanceRoom`.
fn instance_room(s: &str) -> bool {
    let mut c = Cur::new(s);
    let base = if c.lit("dungeon:m") {
        c.whole(9).is_some()
    } else {
        c.lit("interior:m") && c.whole(9).is_some() && c.lit(".") && c.whole(7).is_some()
    };
    base && instance_tag(&mut c) && c.end()
}

/// instanceRoom.js `instanceOfWord`'s pattern: `^[0-9a-f]{16}\.[0-9a-f]{8}$`.
fn instance_word(v: Option<&Value>) -> bool {
    st(v).is_some_and(|s| {
        let mut c = Cur::new(s);
        c.run(16, 16, hex) && c.lit(".") && c.run(8, 8, hex) && c.end()
    })
}

/// What privateInterior.js `privateInteriorOf` reads a room as.
enum Private {
    Caravan,
    Boat(f64),
    Room(f64),
}

/// privateInterior.js `privateInteriorOf`.
fn private_interior_of(s: &str) -> Option<Private> {
    let mut c = Cur::new(s);
    if c.lit("caravan:") {
        return (c.run(24, 24, hex) && c.end()).then_some(Private::Caravan);
    }
    if !(c.lit("owned:") && c.run(32, 32, hex) && c.lit(".") && c.run(16, 16, hex) && c.lit(":")) {
        return None;
    }
    let mut b = c;
    if b.lit("boat.") {
        let uid = b.whole(15)? as f64;
        return (b.end() && uid <= SAFE_MAX).then_some(Private::Boat(uid));
    }
    let map = c.zero_or_whole(9)?;
    let key = if c.lit(".") {
        c.zero_or_whole(9)?
    } else {
        return None;
    };
    (c.end() && map <= 0xffff_ffff && key <= 0xffff_ffff && key != 0)
        .then_some(Private::Room(key as f64))
}

/// `isWorldRoom(v) || isCellRoom(v) || privateInteriorOf(v)`: a room a spectator can stand in.
fn standing_room(v: Option<&Value>) -> bool {
    let s = coerce(v);
    world_room(&s) || cell_room(&s) || st(v).and_then(private_interior_of).is_some()
}

// ---------------------------------------------------------------- wire.js's shared helpers

const B: f64 = lim::WORLD_PIXEL_BOUND as f64;
const POSE_BOUND: f64 = lim::POSE_BOUND as f64;
const POSE_Y_BOUND: f64 = lim::POSE_Y_BOUND as f64;

/// wire.js `worldPixelOk`.
fn world_pixel_ok(v: Option<&Value>) -> bool {
    is_int(v).is_some_and(|f| f.abs() < B)
}

/// wire.js `worldPixelIn`: clamped into the world.
fn world_pixel_in(v: Option<&Value>) -> Option<f64> {
    numf(v).map(|f| f.floor().clamp(1.0 - B, B - 1.0))
}

/// wire.js `uint`.
fn uint(v: Option<&Value>, max: f64) -> Option<f64> {
    nonneg(v).map(|f| f.floor().min(max))
}

/// wire.js `stampOf`.
fn stamp(v: Option<&Value>) -> Option<&Value> {
    nonneg(v).and(v)
}

/// core `nameAllowed`.
fn name_allowed(s: &str) -> bool {
    super::core::name_allowed(&Value::String(s.into())) == Value::Bool(true)
}

/// core `sanitizeName` (`undefined` reads as null).
fn sanitize_name(v: Option<&Value>) -> Value {
    super::core::sanitize_name(v.unwrap_or(&Value::Null))
}

/// wire.js `sanitizeLabel`: printable ASCII, spaces collapsed, trimmed, cut, filtered unless told not to.
fn sanitize_label(v: Option<&Value>, max: usize, filter: bool) -> String {
    let kept: String = coerce(v)
        .chars()
        .filter(|c| (' '..='~').contains(c))
        .collect();
    let collapsed = kept
        .split(' ')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let cut = collapsed
        .get(..max.min(collapsed.len()))
        .unwrap_or_default()
        .trim();
    if cut.is_empty() || (filter && !name_allowed(cut)) {
        return String::new();
    }
    cut.to_string()
}

// ---------------------------------------------------------------- the social hub

const SOCIAL_ACTS: [(&str, &str); 11] = [
    ("friend.request", "target"),
    ("friend.accept", "acct"),
    ("friend.decline", "acct"),
    ("friend.cancel", "acct"),
    ("friend.remove", "acct"),
    ("party.invite", "target"),
    ("party.accept", "party"),
    ("party.decline", "party"),
    ("party.leave", ""),
    ("party.kick", "acct"),
    ("party.lead", "acct"),
];
const NOTE_CODES: [&str; 9] = [
    "friend.requested",
    "friend.accepted",
    "party.invited",
    "party.declined",
    "party.joined",
    "party.left",
    "party.kicked",
    "party.leader",
    "party.lapsed",
];
const SOCIAL_KINDS: [&str; 6] = ["state", "presence", "party", "invite", "note", "error"];

/// wire.js `validSocialAct`.
pub fn valid_social_act(v: &Value) -> Value {
    social_act(v).unwrap_or(Value::Null)
}

fn social_act(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    let k = st(m.get("k"))?;
    let needs = SOCIAL_ACTS.iter().find(|(a, _)| *a == k)?.1;
    // named and not by the wire's id law refuses; not named at all is nothing
    let named = |key: &str| match m.get(key) {
        None => Some(None),
        x => id_of(x).map(Some),
    };
    let (acct, peer, party) = (named("acct")?, named("peer")?, named("party")?);
    match needs {
        "acct" if acct.is_none() => return None,
        "party" if party.is_none() => return None,
        "target" if acct.is_some() == peer.is_some() => return None,
        _ => {}
    }
    let mut out = json!({ "k": k });
    if let Some(a) = acct.filter(|_| needs == "acct" || needs == "target") {
        out["acct"] = a.into();
    }
    if let Some(p) = peer.filter(|_| needs == "target") {
        out["peer"] = p.into();
    }
    if let Some(p) = party.filter(|_| needs == "party") {
        out["party"] = p.into();
    }
    Some(out)
}

/// wire.js `validSocialRow`.
fn social_row(r: Option<&Value>) -> Option<Obj> {
    let o = obj(r)?;
    let acct = id_of(o.get("acct"))?;
    let mut peers: Vec<&str> = Vec::new();
    if let Some(Value::Array(a)) = o.get("peers") {
        for id in a.iter().filter_map(|v| id_of(Some(v))) {
            if !peers.contains(&id) && peers.len() < lim::ACCOUNT_TABS_MAX as usize {
                peers.push(id);
            }
        }
    }
    let row = json!({
        "acct": acct,
        "name": sanitize_name(o.get("name")),
        "online": truthy(o.get("online")),
        "seen": cv(stamp(o.get("seen"))),
        "peers": peers,
    });
    row.as_object().cloned()
}

/// wire.js `validPendingRow`.
fn pending_row(r: Option<&Value>) -> Option<Value> {
    let mut row = social_row(r)?;
    row.insert("at".into(), stamp(at(r, "at"))?.clone());
    Some(Value::Object(row))
}

/// wire.js `validMemberRow`.
fn member_row(r: Option<&Value>) -> Option<Value> {
    let mut row = social_row(r)?;
    let p = at(r, "p");
    let pose = if nullish(p) {
        Value::Null
    } else {
        party_pose(p)?
    };
    row.insert("p".into(), pose);
    Some(Value::Object(row))
}

/// wire.js `validPartyView`.
fn party_view(v: Option<&Value>) -> Option<Value> {
    let o = obj(v)?;
    let (id, leader) = (id_of(o.get("id"))?, id_of(o.get("leader"))?);
    let list = o.get("members")?.as_array()?;
    if list.len() > lim::PARTY_MAX as usize {
        return None;
    }
    let members = list
        .iter()
        .map(|r| member_row(Some(r)))
        .collect::<Option<Vec<_>>>()?;
    if !members.iter().any(|m| m["acct"] == leader) {
        return None;
    }
    Some(json!({ "id": id, "leader": leader, "members": members }))
}

/// wire.js `validInvite`.
fn invite(v: Option<&Value>) -> Option<Obj> {
    let o = obj(v)?;
    let party = id_of(o.get("party"))?;
    let from = social_row(o.get("from"))?;
    let (at_, expires) = (stamp(o.get("at"))?, stamp(o.get("expires"))?);
    let list = o.get("members")?.as_array()?;
    if list.len() > lim::PARTY_MAX as usize {
        return None;
    }
    let members = list
        .iter()
        .map(|r| {
            let acct = id_of(at(Some(r), "acct"))?;
            Some(json!({ "acct": acct, "name": sanitize_name(at(Some(r), "name")) }))
        })
        .collect::<Option<Vec<_>>>()?;
    let out = json!({
        "party": party,
        "from": { "acct": cv(from.get("acct")), "name": cv(from.get("name")) },
        "members": members,
        "at": at_,
        "expires": expires,
    });
    out.as_object().cloned()
}

/// `{...a, ...b}` as a value.
fn merged(mut a: Obj, b: Obj) -> Value {
    a.extend(b);
    Value::Object(a)
}

/// wire.js `validSocialFrame`.
pub fn valid_social_frame(v: &Value) -> Value {
    social_frame(v).unwrap_or(Value::Null)
}

fn social_frame(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    if st(m.get("t")) != Some("social") {
        return None;
    }
    let k = st(m.get("k")).filter(|k| SOCIAL_KINDS.contains(k))?;
    let head = |k: &str| {
        json!({ "t": "social", "k": k })
            .as_object()
            .cloned()
            .unwrap_or_default()
    };
    match k {
        "state" => {
            let acct = id_of(m.get("acct"))?;
            fn list(
                v: Option<&Value>,
                max: i64,
                one: impl Fn(Option<&Value>) -> Option<Value>,
            ) -> Option<Vec<Value>> {
                if nullish(v) {
                    return Some(Vec::new());
                }
                v?.as_array()?
                    .iter()
                    .take(max as usize)
                    .map(|r| one(Some(r)))
                    .collect()
            }
            let friends = list(m.get("friends"), lim::FRIENDS_MAX, |r| {
                social_row(r).map(Value::Object)
            })?;
            let inbox = list(m.get("in"), lim::PENDING_MAX, pending_row)?;
            let outbox = list(m.get("out"), lim::PENDING_MAX, pending_row)?;
            let invites = list(m.get("invites"), lim::PENDING_MAX, |r| {
                invite(r).map(Value::Object)
            })?;
            let party = if nullish(m.get("party")) {
                Value::Null
            } else {
                party_view(m.get("party"))?
            };
            let peers = social_row(Some(v)).map(|r| cv(r.get("peers")))?;
            Some(json!({
                "t": "social", "k": "state", "acct": acct, "name": sanitize_name(m.get("name")), "peers": peers,
                "friends": friends, "in": inbox, "out": outbox, "party": party, "invites": invites,
            }))
        }
        "presence" => Some(merged(head(k), social_row(Some(v))?)),
        "party" => {
            let party = if nullish(m.get("party")) {
                Value::Null
            } else {
                party_view(m.get("party"))?
            };
            Some(json!({ "t": "social", "k": "party", "party": party }))
        }
        "invite" => Some(merged(head(k), invite(Some(v))?)),
        "note" => {
            let code = st(m.get("code")).filter(|c| NOTE_CODES.contains(c))?;
            let name = if nullish(m.get("name")) {
                Value::Null
            } else {
                sanitize_name(m.get("name"))
            };
            Some(
                json!({ "t": "social", "k": "note", "code": code, "acct": id_of(m.get("acct")), "name": name }),
            )
        }
        _ => {
            let text = sanitize_label(m.get("m"), lim::SOCIAL_ERROR_MAX as usize, false);
            (!text.is_empty()).then(|| json!({ "t": "social", "k": "error", "m": text }))
        }
    }
}

// ---------------------------------------------------------------- the party pose

const PARTY_REST_HOURS_MAX: f64 = 99.0;
const PARTY_REST_KINDS: [&str; 3] = ["bed", "camp", "rough"];

/// `[0, 1, 2].includes(v)`: a rest's mode.
fn rest_mode(v: Option<&Value>) -> Option<f64> {
    numf(v).filter(|m| [0.0, 1.0, 2.0].contains(m))
}

/// A rest's hours: rounded and held in `0..=PARTY_REST_HOURS_MAX`.
fn rest_hours(v: Option<&Value>) -> Option<f64> {
    numf(v).map(|h| round(h).clamp(0.0, PARTY_REST_HOURS_MAX))
}

/// A clock stamp a pose carries: rounded, never below zero, or null.
fn pose_stamp(v: Option<&Value>) -> Value {
    numf(v).map_or(Value::Null, |f| num(round(f).max(0.0)))
}

/// `round(x * 100) / 100`.
fn cents(x: f64) -> Value {
    num(round(x * 100.0) / 100.0)
}

/// wire.js `BOUNTY_POSE_ID_RE`: `^\d{1,7}\.-?\d{1,4}\.-?\d{1,4}\.[0-3]\.\d{1,2}$`.
fn bounty_id(s: &str) -> bool {
    let mut c = Cur::new(s);
    c.run(1, 7, digit)
        && c.lit(".")
        && {
            c.lit("-");
            c.run(1, 4, digit)
        }
        && c.lit(".")
        && {
            c.lit("-");
            c.run(1, 4, digit)
        }
        && c.lit(".")
        && c.run(1, 1, |b| (b'0'..=b'3').contains(&b))
        && c.lit(".")
        && c.run(1, 2, digit)
        && c.end()
}

/// wire.js `validPartyPose`.
pub fn valid_party_pose(v: &Value) -> Value {
    party_pose(Some(v)).unwrap_or(Value::Null)
}

fn party_pose(pv: Option<&Value>) -> Option<Value> {
    let p = obj(pv)?;
    let g = |k: &str| p.get(k);
    let (px, py) = (world_pixel_in(g("px"))?, world_pixel_in(g("py"))?);
    let inn = if is(g("in"), 1.0) {
        1.0
    } else if is(g("in"), 2.0) {
        2.0
    } else {
        0.0
    };
    let mut out = Obj::new();
    let mut put = |k: &str, v: Value| {
        out.insert(k.into(), v);
    };
    put("px", num(px));
    put("py", num(py));
    put("in", num(inn));
    put(
        "loc",
        sanitize_label(g("loc"), lim::PARTY_LOC_MAX as usize, true).into(),
    );
    for k in ["h", "hm", "f", "fm", "m", "mm"] {
        let v = numf(g(k)).filter(|v| *v >= 0.0 && *v <= lim::FOE_HEALTH_MAX as f64)?;
        put(k, num(round(v)));
    }
    let race = st(g("race")).filter(|r| all(r, 1, 16, |c| c.is_ascii_alphabetic()));
    put("race", race.unwrap_or("Breton").into());
    put(
        "gender",
        if st(g("gender")) == Some("female") {
            "female"
        } else {
            "male"
        }
        .into(),
    );
    put("face", num(uint(g("face"), 9.0).unwrap_or(0.0)));
    let bk = if inn == 2.0 {
        uint(g("bk"), 4_294_967_295.0)
    } else {
        None
    };
    put("bk", bk.map_or(Value::Null, num));
    if inn != 0.0 && st(g("ins")).is_some_and(instance_room) {
        put("ins", cv(g("ins")));
    }
    // a rest, or a proposal of one, with one bad number is no rest at all: the whole pose is refused
    let rest = g("rest");
    if nullish(rest) {
        put("rest", Value::Null);
    } else {
        let r = obj(rest)?;
        let mode = rest_mode(r.get("mode"))?;
        let (left, total) = (
            rest_hours(r.get("hoursRemaining"))?,
            rest_hours(r.get("totalHours"))?,
        );
        let kind = r.get("kind");
        if !nullish(kind) && !st(kind).is_some_and(|k| PARTY_REST_KINDS.contains(&k)) {
            return None;
        }
        put(
            "rest",
            json!({ "mode": num(mode), "hoursRemaining": num(left), "totalHours": num(total), "kind": if nullish(kind) { Value::Null } else { cv(kind) } }),
        );
    }
    let pending = g("restPending");
    if nullish(pending) {
        put("restPending", Value::Null);
    } else {
        let r = obj(pending)?;
        let mode = rest_mode(r.get("mode"))?;
        let hours = rest_hours(r.get("hours"))?;
        put(
            "restPending",
            json!({ "mode": num(mode), "hours": num(hours) }),
        );
    }
    put("ready", (g("ready") == Some(&Value::Bool(true))).into());
    put("readyAt", pose_stamp(g("readyAt")));
    if let Some(rz) = obj(g("rz")) {
        if let (Some(to), Some(a)) = (id_of(rz.get("to")), numf(rz.get("at"))) {
            put("rz", json!({ "to": to, "at": num(round(a).max(0.0)) }));
        }
    }
    if let Some(dd) = obj(g("dd")) {
        let k = st(dd.get("k")).filter(|k| all(k, 1, 96, |c| word(c) || b":.,-".contains(&c)));
        let n = |key: &str| numf(dd.get(key));
        if let (Some(k), Some(x), Some(y), Some(z), Some(a)) = (k, n("x"), n("y"), n("z"), n("at"))
        {
            if x.abs() <= POSE_BOUND && z.abs() <= POSE_BOUND && y.abs() <= POSE_Y_BOUND {
                let mut d = json!({ "k": k, "x": cv(dd.get("x")), "y": cv(dd.get("y")), "z": cv(dd.get("z")) });
                if n("fy").is_some_and(|fy| fy.abs() <= POSE_Y_BOUND) {
                    d["fy"] = cv(dd.get("fy"));
                }
                d["at"] = num(round(a).max(0.0));
                put("dd", d);
            }
        }
    }
    if is(g("fg"), 1.0) {
        put("fg", num(1.0));
    }
    put("voteAt", pose_stamp(g("voteAt")));
    put("restEnemyAt", pose_stamp(g("restEnemyAt")));
    put("restCancelFor", id_of(g("restCancelFor")).into());
    put("restCancelAt", pose_stamp(g("restCancelAt")));
    put("restStartedAt", pose_stamp(g("restStartedAt")));
    if let Some(tv) = obj(g("tv")) {
        if world_pixel_ok(tv.get("x"))
            && world_pixel_ok(tv.get("y"))
            && int_in(tv.get("o"), 0.0, 7.0)
            && nonneg(tv.get("at")).is_some()
        {
            let at_ = nonneg(tv.get("at")).map_or(Value::Null, |a| num(round(a)));
            let go = nonneg(tv.get("go")).map_or(Value::Null, |a| num(round(a)));
            put(
                "tv",
                json!({ "x": cv(tv.get("x")), "y": cv(tv.get("y")), "o": cv(tv.get("o")), "at": at_, "go": go }),
            );
        }
    }
    if let Some(Value::Array(a)) = g("fx") {
        let mut fx = Vec::new();
        for e in a
            .iter()
            .take(lim::PARTY_FX_MAX as usize)
            .filter_map(Value::as_object)
        {
            let r = uint(e.get("r"), lim::PARTY_FX_ROUNDS_MAX as f64);
            let (true, Some(r)) = (int_in(e.get("i"), 0.0, lim::CAST_ICON_MAX as f64), r) else {
                continue;
            };
            let n = sanitize_label(e.get("n"), lim::PARTY_FX_NAME_MAX as usize, true);
            let mut row = json!({ "i": cv(e.get("i")), "r": num(r), "n": n });
            if is(e.get("d"), 1.0) {
                row["d"] = num(1.0);
            }
            fx.push(row);
        }
        if !fx.is_empty() {
            put("fx", fx.into());
        }
    }
    if is(g("rs"), 1.0) {
        put("rs", num(1.0));
    }
    if let Some(tw) = obj(g("tw")) {
        let (sx, sz, h) = (tw.get("sx"), tw.get("sz"), tw.get("h"));
        let near = |v| is_int(v).is_some_and(|f| f.abs() <= POSE_BOUND);
        let spot = (nullish(sx) && nullish(sz)) || (near(sx) && near(sz));
        let (at_, go) = (nonneg(tw.get("at")), nonneg(tw.get("go")));
        if let (true, Some(a), Some(go)) = (
            spot && world_pixel_ok(tw.get("x"))
                && world_pixel_ok(tw.get("y"))
                && (nullish(h) || nonneg(h).is_some()),
            at_,
            go,
        ) {
            let hv = if nullish(h) {
                Value::Null
            } else {
                numf(h).map_or(Value::Null, |x| num(round(x)))
            };
            let mut w = json!({ "x": cv(tw.get("x")), "y": cv(tw.get("y")), "at": num(round(a)), "go": num(round(go)), "h": hv });
            if !nullish(sx) {
                w["sx"] = cv(sx);
                w["sz"] = cv(sz);
            }
            put("tw", w);
        }
    }
    if let Some(t) = nonneg(g("ts")) {
        put("ts", num(round(t)));
    }
    if is(g("nr"), 1.0) {
        put("nr", num(1.0));
    }
    if safe(g("lv")).is_some_and(|l| (1.0..=lim::BOUNTY_POSE_LV_MAX as f64).contains(&l)) {
        put("lv", cv(g("lv")));
    }
    if let Some(Value::Array(a)) = g("bq") {
        let mut bq = Vec::new();
        for r in a
            .iter()
            .take(lim::BOUNTY_POSE_MAX as usize)
            .filter_map(Value::as_object)
        {
            let Some(i) = st(r.get("i")).filter(|i| bounty_id(i)) else {
                continue;
            };
            let k = uint(r.get("k"), lim::BOUNTY_POSE_KILLS_MAX as f64);
            let t = uint(r.get("t"), lim::BOUNTY_POSE_MINUTE_MAX as f64);
            let mut row = json!({ "i": i });
            if is(r.get("s"), 1.0) {
                row["s"] = num(1.0);
            }
            if is(r.get("c"), 1.0) {
                row["c"] = num(1.0);
            }
            if let Some(k) = k.filter(|k| *k > 0.0) {
                row["k"] = num(k);
            }
            if is(r.get("a"), 1.0) {
                row["a"] = num(1.0);
            }
            if let (true, Some(t)) = (is(r.get("c"), 1.0), t) {
                row["t"] = num(t);
            }
            bq.push(row);
        }
        if !bq.is_empty() {
            put("bq", bq.into());
        }
    }
    for k in ["tr", "td"] {
        if let Some(t) = nonneg(g(k)) {
            put(k, num(round(t)));
        }
    }
    if let (true, Some(x), Some(y), Some(z)) =
        (inn == 0.0, numf(g("wx")), numf(g("wy")), numf(g("wz")))
    {
        if x.abs() <= POSE_BOUND && z.abs() <= POSE_BOUND && y.abs() <= POSE_Y_BOUND {
            put("wx", num(round(x)));
            put("wy", cents(y));
            put("wz", num(round(z)));
        }
    }
    if int_in(g("cl"), 1.0, lim::PARTY_LEVEL_MAX as f64) {
        put("cl", cv(g("cl")));
    }
    if let Some(Value::Array(a)) = g("qk") {
        let mut qk = Vec::new();
        for r in a
            .iter()
            .take(lim::KEPT_KILL_POSE_MAX as usize)
            .filter_map(Value::as_object)
        {
            let q = st(r.get("q")).filter(|q| all(q, 1, 80, |c| word(c) || b"$.-".contains(&c)));
            let s = st(r.get("s")).filter(|s| all(s, 1, 48, |c| word(c) || b".#=-".contains(&c)));
            if let (Some(q), Some(s), true) =
                (q, s, int_in(r.get("i"), 0.0, lim::KEPT_KILL_SEQ_MAX as f64))
            {
                qk.push(json!({ "q": q, "s": s, "i": cv(r.get("i")) }));
            }
        }
        if !qk.is_empty() {
            put("qk", qk.into());
        }
    }
    if int_in(g("ly"), 1.0, lim::LAYERS_MAX as f64 - 1.0) {
        put("ly", cv(g("ly")));
    }
    if standing_room(g("rk")) {
        put("rk", cv(g("rk")));
    }
    if let Some(pg) = obj(g("pg")) {
        let k = st(pg.get("k")).filter(|k| all(k, 1, 96, |c| word(c) || b":.,-".contains(&c)));
        let n = |key: &str| numf(pg.get(key));
        if let (Some(k), Some(x), Some(y), Some(z), Some(a)) =
            (k, n("x"), n("y"), n("z"), nonneg(pg.get("at")))
        {
            if x.abs() <= POSE_BOUND && z.abs() <= POSE_BOUND && y.abs() <= POSE_Y_BOUND {
                let mut o = json!({ "k": k, "x": cents(x), "y": cents(y), "z": cents(z), "at": num(round(a)) });
                if let Some(name) =
                    st(pg.get("n")).filter(|s| all(s, 1, 48, |c| word(c) || b" .'-".contains(&c)))
                {
                    o["n"] = name.into();
                }
                if is(pg.get("e"), 1.0) {
                    o["e"] = num(1.0);
                }
                put("pg", o);
            }
        }
    }
    Some(Value::Object(out))
}

/// wire.js `validPartyFrame`.
pub fn valid_party_frame(v: &Value) -> Value {
    let Some(m) = v.as_object().filter(|m| st(m.get("t")) == Some("party")) else {
        return Value::Null;
    };
    match (id_of(m.get("acct")), party_pose(m.get("p"))) {
        (Some(acct), Some(p)) => json!({ "t": "party", "acct": acct, "p": p }),
        _ => Value::Null,
    }
}

// ---------------------------------------------------------------- the party's maps and quests

/// wire.js `validAmapRow`: `^(?:act:)?\d{1,5}:\d{1,10}$`, 24 units at most.
fn amap_row(s: &str) -> bool {
    let mut c = Cur::new(s);
    c.lit("act:");
    s.len() <= 24 && c.run(1, 5, digit) && c.lit(":") && c.run(1, 10, digit) && c.end()
}

/// wire.js `validAmapDungeon`: `^-?\d{1,4}\/[^\u0000-\u001f\u007f]{1,64}$`, 72 units at most.
fn amap_dungeon(s: &str) -> bool {
    let mut c = Cur::new(s);
    c.lit("-");
    if js_len(s) > 72 || !c.run(1, 4, digit) || !c.lit("/") {
        return false;
    }
    // the first '/' is the one after the digits, so the rest is everything past it
    let rest = s.split_once('/').map_or("", |(_, r)| r);
    (1..=64).contains(&js_len(rest))
        && !rest.chars().any(|ch| (ch as u32) <= 0x1f || ch == '\u{7f}')
}

fn amap(m: Option<&Value>) -> Option<Obj> {
    let k = st(at(m, "k")).filter(|k| amap_dungeon(k))?;
    let list = at(m, "r")?.as_array()?;
    if list.is_empty() || list.len() > lim::AMAP_KEYS_MAX as usize {
        return None;
    }
    let mut r: Vec<&str> = Vec::new();
    for v in list {
        let row = st(Some(v)).filter(|s| amap_row(s))?;
        if !r.contains(&row) {
            r.push(row);
        }
    }
    json!({ "k": k, "r": r }).as_object().cloned()
}

/// wire.js `amapBody`.
pub fn amap_body(v: &Value) -> Value {
    amap(Some(v)).map_or(Value::Null, Value::Object)
}

/// wire.js `validAmapFrame`.
pub fn valid_amap_frame(v: &Value) -> Value {
    let Some(m) = v.as_object().filter(|m| st(m.get("t")) == Some("amap")) else {
        return Value::Null;
    };
    let (Some(acct), Some(body)) = (id_of(m.get("acct")), amap(Some(v))) else {
        return Value::Null;
    };
    let name = if nullish(m.get("name")) {
        Value::Null
    } else {
        sanitize_name(m.get("name"))
    };
    let head = json!({ "t": "amap", "acct": acct, "name": name });
    merged(head.as_object().cloned().unwrap_or_default(), body)
}

/// wire.js `validQuestFrame`.
pub fn valid_quest_frame(v: &Value) -> Value {
    quest_frame(v).unwrap_or(Value::Null)
}

fn quest_frame(v: &Value) -> Option<Value> {
    let m = v.as_object().filter(|m| st(m.get("t")) == Some("quest"))?;
    let acct = id_of(m.get("acct"))?;
    let name = if nullish(m.get("name")) {
        Value::Null
    } else {
        sanitize_name(m.get("name"))
    };
    let q = obj(m.get("quest"))?;
    let cut =
        |k: &str| st(q.get(k)).map_or(String::new(), |s| js_slice(s, lim::QUEST_NAME_MAX as usize));
    let (quest_name, display_name) = (cut("questName"), cut("displayName"));
    let data = obj(q.get("data"))?;
    if quest_name.is_empty() {
        return None;
    }
    Some(json!({
        "t": "quest", "acct": acct, "name": name,
        "quest": { "questName": quest_name, "displayName": display_name, "data": data },
    }))
}

// ---------------------------------------------------------------- the travellers

const TRAV_KEYS: [&str; 7] = ["px", "py", "fx", "fy", "h", "m", "tv"];
const TRAV_MODES_LEN: f64 = 4.0;

/// wire.js `validTravellerMark`, with the mark's pixel for its words.
fn trav_mark(pv: Option<&Value>) -> Option<(Value, f64, f64)> {
    let p = obj(pv)?;
    if p.keys().any(|k| !TRAV_KEYS.contains(&k.as_str())) {
        return None;
    }
    let whole = |k: &str, max: f64| int_in(p.get(k), 0.0, max).then(|| cv(p.get(k)));
    let pixel = |k: &str| is_int(p.get(k)).filter(|f| f.abs() < B);
    let (px, py) = (pixel("px")?, pixel("py")?);
    let (fx, fy, h, m) = (
        whole("fx", 255.0)?,
        whole("fy", 255.0)?,
        whole("h", 255.0)?,
        whole("m", TRAV_MODES_LEN - 1.0)?,
    );
    let tv = p.get("tv");
    let tv = if nullish(tv) || is(tv, 0.0) {
        0.0
    } else if is(tv, 1.0) {
        1.0
    } else {
        return None;
    };
    let out = json!({ "px": cv(p.get("px")), "py": cv(p.get("py")), "fx": fx, "fy": fy, "h": h, "m": m, "tv": num(tv) });
    Some((out, px, py))
}

/// wire.js `OW_BAND_ID_RE` / `OW_RAIDER_ID_RE`: `^<lead>-?\d{1,4}\.-?\d{1,4}\.\d{1,9}$`.
fn ow_id(s: &str, lead: &str) -> bool {
    let mut c = Cur::new(s);
    c.lit(lead)
        && {
            c.lit("-");
            c.run(1, 4, digit)
        }
        && c.lit(".")
        && {
            c.lit("-");
            c.run(1, 4, digit)
        }
        && c.lit(".")
        && c.run(1, 9, digit)
        && c.end()
}

/// wire.js `validTravWord`.
fn trav_word(v: Option<&Value>, lead: &str, px: f64, py: f64) -> Option<Vec<Value>> {
    let list = v?.as_array()?;
    if list.len() > lim::TRAV_BANDS_MAX as usize {
        return None;
    }
    let (mut out, mut seen) = (Vec::new(), Vec::new());
    for e in list {
        let [id, x, z, flag] = e.as_array()?.as_slice() else {
            return None;
        };
        let id = id
            .as_str()
            .filter(|s| ow_id(s, lead) && !seen.contains(s))?;
        let (one, two) = (is(Some(flag), 1.0), is(Some(flag), 2.0));
        if !one && !two {
            return None;
        }
        if one {
            let (x, z) = (is_int(Some(x))?, is_int(Some(z))?);
            let unit = lim::PIXEL_UNITS as f64;
            let (cx, cy) = ((x / unit).floor(), 499.0 - (z / unit).floor());
            let near = (cx - px).abs().max((cy - py).abs()) <= lim::TRAV_CHASE_NEAR_PX as f64;
            if cx.abs() >= B || cy.abs() >= B || !near {
                return None;
            }
        }
        if two && (!is(Some(x), 0.0) || !is(Some(z), 0.0)) {
            return None;
        }
        seen.push(id);
        out.push(json!([id, x, z, flag]));
    }
    Some(out)
}

/// wire.js `validTravWords`.
fn trav_words(m: &Value, px: f64, py: f64) -> Option<Obj> {
    let mut out = Obj::new();
    for (k, lead) in [("bd", "b"), ("sr", "r")] {
        let v = at(Some(m), k);
        if nullish(v) {
            continue;
        }
        let w = trav_word(v, lead, px, py)?;
        if !w.is_empty() {
            out.insert(k.into(), w.into());
        }
    }
    Some(out)
}

/// wire.js `validTravellerMark`.
pub fn valid_traveller_mark(v: &Value) -> Value {
    trav_mark(Some(v)).map_or(Value::Null, |(p, _, _)| p)
}

/// wire.js `validTravWords(m, validTravellerMark(m.p))`, null when the mark is refused.
pub fn valid_trav_words(v: &Value) -> Value {
    trav_mark(at(Some(v), "p"))
        .and_then(|(_, px, py)| trav_words(v, px, py))
        .map_or(Value::Null, Value::Object)
}

/// wire.js `validTravellerFrame`.
pub fn valid_traveller_frame(v: &Value) -> Value {
    traveller_frame(v).unwrap_or(Value::Null)
}

fn traveller_frame(v: &Value) -> Option<Value> {
    let m = v.as_object().filter(|m| st(m.get("t")) == Some("trav"))?;
    let id = id_of(m.get("id"))?;
    let mark = match m.get("p") {
        Some(Value::Null) => None,
        p => Some(trav_mark(p)?),
    };
    // a chase word refused is dropped, never the mark
    let words = mark
        .as_ref()
        .and_then(|(_, px, py)| trav_words(v, *px, *py))
        .unwrap_or_default();
    let mut out = json!({
        "t": "trav", "id": id, "name": sanitize_name(m.get("name")), "sub": id_of(m.get("sub")),
        "p": mark.map_or(Value::Null, |(p, _, _)| p),
    })
    .as_object()
    .cloned()
    .unwrap_or_default();
    out.extend(words);
    if let Value::Object(badge) = super::peers::read_badge(v) {
        out.extend(badge);
    }
    out.insert("lv".into(), super::peers::read_renown(v));
    out.insert("gt".into(), super::peers::read_guild_tag(v));
    out.insert("rb".into(), super::peers::read_ribbon(v));
    Some(Value::Object(out))
}

// ---------------------------------------------------------------- homes and yards

const HOME_ORDER_KEYS_MAX: usize = 16;
const HOME_KEY_MAX: f64 = 16_777_216.0;
const YARD_WORDS_MAX: usize = 256;

/// homeLaw.js `homeMapIdOk`.
fn home_map_id_ok(v: Option<&Value>) -> bool {
    int_in(v, 1.0, 4_294_967_295.0)
}

/// wire.js `validHomeWord`.
fn home_word(w: &Value) -> Option<Value> {
    let o = w.as_object()?;
    if !home_map_id_ok(o.get("m")) || !safe(o.get("i")).is_some_and(|i| i > 0.0) {
        return None;
    }
    let (u, d) = (o.get("u")?.as_array()?, o.get("d")?.as_array()?);
    let mut keys: Vec<f64> = Vec::new();
    for k in u.iter().chain(d) {
        let k = is_int(Some(k)).filter(|k| *k > 0.0 && *k <= HOME_KEY_MAX)?;
        if keys.contains(&k) {
            return None;
        }
        keys.push(k);
    }
    if keys.is_empty() || keys.len() > HOME_ORDER_KEYS_MAX {
        return None;
    }
    Some(json!({ "m": cv(o.get("m")), "u": u, "d": d, "i": cv(o.get("i")) }))
}

/// A frame's `l`, every word kept by `one`, or null.
fn word_list(v: &Value, max: usize, one: impl Fn(&Value) -> Option<Value>) -> Value {
    let Some(l) = truthy(Some(v))
        .then(|| at(Some(v), "l"))
        .flatten()
        .and_then(Value::as_array)
    else {
        return Value::Null;
    };
    if l.is_empty() || l.len() > max {
        return Value::Null;
    }
    l.iter()
        .map(one)
        .collect::<Option<Vec<_>>>()
        .map_or(Value::Null, Value::Array)
}

/// wire.js `validHomeFrame`.
pub fn valid_home_frame(v: &Value) -> Value {
    word_list(v, lim::HOME_WORDS_MAX as usize, home_word)
}

/// yardWordLaw.js `validYardWord`.
fn yard_word(w: &Value) -> Option<Value> {
    let [m, c, v] = w.as_array()?.as_slice() else {
        return None;
    };
    let cell_max = (HOME_KEY_MAX / 256.0).floor();
    let ok = home_map_id_ok(Some(m))
        && int_in(Some(c), 0.0, cell_max)
        && safe(Some(v)).is_some_and(|v| v > 0.0);
    ok.then(|| json!([m, c, v]))
}

/// yardWordLaw.js `validYardFrame`.
pub fn valid_yard_frame(v: &Value) -> Value {
    word_list(v, YARD_WORDS_MAX, yard_word)
}

// ---------------------------------------------------------------- the hub's shards

/// hubShards.js `canon`: written as the number writes itself, and below `n`.
fn canon(d: &[u8], n: i64) -> bool {
    !(d.len() > 1 && d.first() == Some(&b'0')) && value(d) < n as u64
}

/// hubShards.js `isChannelShard(key) || isChannelBus(key)`.
fn channel_key(key: Option<&Value>) -> bool {
    let s = coerce(key);
    let mut c = Cur::new(&s);
    if c.lit("chat:world.") {
        return c
            .take(1, 2, digit)
            .is_some_and(|d| c.end() && canon(d, lim::HUB_SHARDS));
    }
    if st(key) == Some("chat:world") {
        return true;
    }
    if !c.lit("chat:region.") {
        return false;
    }
    let Some(r) = c.take(1, 2, digit) else {
        return false;
    };
    if c.end() {
        return canon(r, lim::REGION_CHANNELS);
    }
    c.lit(".")
        && c.take(1, 2, digit)
            .is_some_and(|k| c.end() && canon(r, lim::REGION_SPLIT) && canon(k, lim::REGION_SHARDS))
}

/// hubShards.js `hubHopOf`.
pub fn hub_hop_of(v: &Value) -> Value {
    match v.as_object() {
        Some(m) if st(m.get("t")) == Some("hub") && channel_key(m.get("key")) => cv(m.get("key")),
        _ => Value::Null,
    }
}

// ---------------------------------------------------------------- staff events

const STAFF_EVENTS_MAX: usize = 4;
const STAFF_EVENT_KINDS_MAX: usize = 12;
const STAFF_EVENT_KIND_MAX: f64 = 4095.0;
const STAFF_EVENT_KINDS_BARRED: [f64; 2] = [39.0, 146.0];
const STAFF_EVENT_TOTAL_MAX: f64 = 500.0;
const STAFF_EVENT_METER_MAX: f64 = 500.0;
const STAFF_BOSS_SIZE_MIN: f64 = 150.0;
const STAFF_BOSS_SIZE_MAX: f64 = 300.0;
const STAFF_BOSS_HEALTH_MAX: f64 = 100.0;
const STAFF_BOSS_HEALTH_DEFAULT: f64 = 10.0;
const STAFF_BOSS_HP_MAX: f64 = 1_000_000.0;
const STAFF_EVENT_LONGEST_MS: f64 = 86_400_000.0;
const STAFF_EVENT_BY_MAX: usize = 32;
const STAFF_EVENT_PLACE_MAX: usize = 48;
const STAFF_EVENT_WORD_KILLS_MAX: f64 = 9999.0;
const STAFF_EVENT_BOARD_MAX: usize = 10;
const STAFF_EVENT_PIXEL_BOUND: f64 = 8192.0;
const STAFF_EVENT_AREA: f64 = -1.0;
const STAFF_TOWN_INDEX_MIN: f64 = -99_999_999.0;
const STAFF_RECEIPT_WIRE_MAX: usize = 512;
const STAFF_EVENT_OUT_KINDS: [&str; 5] = ["ev", "end", "st", "bd", "rc"];

/// staffEventLaw.js `STAFF_EVENT_ID_RE`.
fn staff_event_id(v: Option<&Value>) -> Option<&str> {
    st(v).filter(|s| all(s, 6, 12, |c| c.is_ascii_digit() || c.is_ascii_lowercase()))
}

/// staffEventLaw.js `worldPx`.
fn staff_px(v: Option<&Value>) -> bool {
    int_in(
        v,
        1.0 - STAFF_EVENT_PIXEL_BOUND,
        STAFF_EVENT_PIXEL_BOUND - 1.0,
    )
}

/// `v ?? d` for a number.
fn or_num(v: Option<&Value>, d: f64) -> Value {
    if nullish(v) {
        num(d)
    } else {
        cv(v)
    }
}

/// `intIn(v ?? d, lo, hi)`.
fn int_or_in(v: Option<&Value>, d: f64, lo: f64, hi: f64) -> bool {
    if nullish(v) {
        (lo..=hi).contains(&d)
    } else {
        int_in(v, lo, hi)
    }
}

/// staffEventLaw.js `clean`: no control characters and no angle brackets, trimmed, cut.
fn clean(v: Option<&Value>, max: usize) -> String {
    let Some(s) = st(v) else {
        return String::new();
    };
    let kept: String = s
        .chars()
        .filter(|c| !((*c as u32) <= 0x1f || matches!(c, '\u{7f}' | '<' | '>')))
        .collect();
    js_slice(js_trim(&kept), max)
}

/// staffEventLaw.js `staffEventKindOk`.
fn staff_kind_ok(v: Option<&Value>) -> bool {
    int_in(v, 0.0, STAFF_EVENT_KIND_MAX)
        && !numf(v).is_some_and(|t| STAFF_EVENT_KINDS_BARRED.contains(&t))
}

/// staffEventLaw.js `staffTownPixelOk`.
fn staff_town_pixel_ok(
    px: Option<&Value>,
    py: Option<&Value>,
    loc: f64,
    rg: Option<&Value>,
) -> bool {
    let bay = int_in(px, 0.0, 999.0) && int_in(py, 0.0, 499.0);
    if loc >= 0.0 {
        bay
    } else {
        staff_px(px) && staff_px(py) && !bay && int_in(rg, 62.0, 70.0)
    }
}

/// staffEventLaw.js `validStaffEvent` (its `staffEventFault` the refusal).
fn staff_event(ev: &Value) -> Option<Value> {
    let e = ev.as_object()?;
    let g = |k: &str| e.get(k);
    let id = staff_event_id(g("id"))?;
    if !int_in(g("rg"), 0.0, 255.0) {
        return None;
    }
    let loc = g("loc");
    let area = is(loc, STAFF_EVENT_AREA);
    if !(area
        || int_in(loc, 0.0, 9999.0)
        || int_in(loc, STAFF_TOWN_INDEX_MIN, STAFF_EVENT_AREA - 1.0))
    {
        return None;
    }
    if !staff_px(g("px")) || !staff_px(g("py")) {
        return None;
    }
    if !area && !staff_town_pixel_ok(g("px"), g("py"), numf(loc).unwrap_or(0.0), g("rg")) {
        return None;
    }
    let mt = g("mt")?.as_array()?;
    if mt.is_empty()
        || mt.len() > STAFF_EVENT_KINDS_MAX
        || !mt.iter().all(|t| staff_kind_ok(Some(t)))
    {
        return None;
    }
    let n = numf(g("n")).filter(|_| int_in(g("n"), 1.0, STAFF_EVENT_TOTAL_MAX))?;
    if !int_in(g("m"), 1.0, STAFF_EVENT_METER_MAX.min(n)) || !staff_kind_ok(g("b")) {
        return None;
    }
    if !int_in(g("bs"), STAFF_BOSS_SIZE_MIN, STAFF_BOSS_SIZE_MAX)
        || !int_or_in(
            g("bh"),
            STAFF_BOSS_HEALTH_DEFAULT,
            1.0,
            STAFF_BOSS_HEALTH_MAX,
        )
        || !int_or_in(g("hp"), 0.0, 0.0, STAFF_BOSS_HP_MAX)
    {
        return None;
    }
    let at_ = safe(g("at")).filter(|a| *a > 0.0)?;
    let ue = g("ue");
    if !(is(ue, 0.0) || safe(ue).is_some_and(|u| u > at_ && u - at_ <= STAFF_EVENT_LONGEST_MS)) {
        return None;
    }
    if !int_or_in(g("fb"), 0.0, 0.0, 99.0) {
        return None;
    }
    let mut kinds: Vec<&Value> = Vec::new();
    for t in mt {
        if !kinds.iter().any(|k| k.as_f64() == t.as_f64()) {
            kinds.push(t);
        }
    }
    Some(json!({
        "id": id, "rg": cv(g("rg")), "loc": cv(loc), "px": cv(g("px")), "py": cv(g("py")),
        "nm": clean(g("nm"), STAFF_EVENT_PLACE_MAX), "ct": if area { num(0.0) } else { bit(g("ct")) },
        "mt": kinds, "n": cv(g("n")), "m": cv(g("m")), "b": cv(g("b")), "bs": cv(g("bs")),
        "bh": or_num(g("bh"), STAFF_BOSS_HEALTH_DEFAULT), "hp": or_num(g("hp"), 0.0), "at": cv(g("at")),
        "ue": cv(ue), "eb": bit(g("eb")), "fb": or_num(g("fb"), 0.0), "by": clean(g("by"), STAFF_EVENT_BY_MAX),
    }))
}

/// staffEventLaw.js `validStaffEventIn`.
pub fn valid_staff_event_in(v: &Value) -> Value {
    staff_event_in(v).unwrap_or(Value::Null)
}

fn staff_event_in(v: &Value) -> Option<Value> {
    let m = v.as_object().filter(|m| st(m.get("k")) == Some("w"))?;
    let g = |k: &str| m.get(k);
    let id = staff_event_id(g("id"))?;
    let ok = staff_px(g("px"))
        && staff_px(g("py"))
        && int_in(g("n"), 0.0, STAFF_EVENT_WORD_KILLS_MAX)
        && int_or_in(g("fb"), 0.0, 0.0, 99.0)
        && int_or_in(g("h"), 0.0, 0.0, STAFF_EVENT_WORD_KILLS_MAX);
    // a flag is 0 or 1, or not said; null is said
    let flags = ["s", "bu", "bk"]
        .iter()
        .all(|k| g(k).is_none() || is(g(k), 0.0) || is(g(k), 1.0));
    (ok && flags).then(|| {
        json!({
            "k": "w", "id": id, "px": cv(g("px")), "py": cv(g("py")), "n": cv(g("n")),
            "s": bit(g("s")), "bu": bit(g("bu")), "bk": bit(g("bk")), "fb": or_num(g("fb"), 0.0), "h": or_num(g("h"), 0.0),
        })
    })
}

/// staffEventLaw.js `validStaffBoard`.
fn staff_board(v: Option<&Value>) -> Option<Value> {
    let top = v?.as_array()?;
    if top.len() > STAFF_EVENT_BOARD_MAX {
        return None;
    }
    top.iter()
        .map(|r| {
            let [name, kills, own] = r.as_array()?.as_slice() else {
                return None;
            };
            let ok = name.is_string() && int_in(Some(kills), 0.0, STAFF_EVENT_WORD_KILLS_MAX);
            ok.then(|| json!([clean(Some(name), 32), kills, bit(Some(own))]))
        })
        .collect::<Option<Vec<_>>>()
        .map(Value::Array)
}

/// staffEventLaw.js `validStaffEventOut`.
pub fn valid_staff_event_out(v: &Value) -> Value {
    staff_event_out(v).unwrap_or(Value::Null)
}

fn staff_event_out(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    let g = |k: &str| m.get(k);
    let k = st(g("k")).filter(|k| STAFF_EVENT_OUT_KINDS.contains(k))?;
    if k == "ev" {
        let mut l: Vec<Value> = Vec::new();
        for e in g("l")?.as_array()? {
            if l.len() >= STAFF_EVENTS_MAX {
                break;
            }
            if let Some(ev) = staff_event(e) {
                if !l.iter().any(|x| x["id"] == ev["id"]) {
                    l.push(ev);
                }
            }
        }
        return Some(json!({ "k": "ev", "l": l }));
    }
    let id = staff_event_id(g("id"))?;
    match k {
        "end" => {
            let why = st(g("why"))
                .filter(|w| ["staff", "boss", "time", "done"].contains(w))
                .unwrap_or("staff");
            Some(json!({ "k": "end", "id": id, "why": why }))
        }
        "bd" => staff_board(g("top")).map(|top| json!({ "k": "bd", "id": id, "top": top })),
        "rc" => st(g("r"))
            .filter(|r| js_len(r) <= STAFF_RECEIPT_WIRE_MAX)
            .map(|r| json!({ "k": "rc", "id": id, "r": r })),
        _ => {
            let ok =
                int_in(g("n"), 0.0, STAFF_EVENT_TOTAL_MAX) && int_or_in(g("fc"), 0.0, 0.0, 99.0);
            ok.then(|| {
                json!({
                    "k": "st", "id": id, "n": cv(g("n")), "bd": bit(g("bd")), "bu": bit(g("bu")), "bk": bit(g("bk")),
                    "fc": or_num(g("fc"), 0.0),
                })
            })
        }
    }
}

// ---------------------------------------------------------------- staff teleports

const STAFF_TP_ERRORS: [&str; 8] = [
    "offline",
    "ambiguous",
    "busy",
    "private",
    "battle",
    "unavailable",
    "denied",
    "frozen",
];
const STAFF_TP_FALLBACKS: [&str; 2] = ["missing", "mismatch"];
const GATE_COURTS_MAX: f64 = 16.0;
const U32_MAX: f64 = 4_294_967_295.0;

/// staffTeleport.js `token`.
fn token(v: Option<&Value>) -> Option<&str> {
    st(v).filter(|s| all(s, 1, 64, id_char))
}

/// staffTeleport.js `finite`: a number within a billion.
fn tp_finite(v: Option<&Value>) -> bool {
    numf(v).is_some_and(|f| f.abs() <= 1e9)
}

/// staffTeleport.js `integer`.
fn tp_int(v: Option<&Value>, max: f64) -> bool {
    int_in(v, 0.0, max)
}

/// staffTeleport.js `point`.
fn point(v: Option<&Value>, len: usize) -> bool {
    v.and_then(Value::as_array)
        .is_some_and(|a| a.len() == len && a.iter().all(|x| tp_finite(Some(x))))
}

/// staffTeleport.js `pixel`.
fn tp_pixel(v: Option<&Value>) -> bool {
    truthy(v) && world_pixel_ok(at(v, "x")) && world_pixel_ok(at(v, "y"))
}

/// staffTeleport.js `label`.
fn label(v: Option<&Value>) -> Option<&str> {
    st(v).filter(|s| {
        !js_trim(s).is_empty()
            && js_len(s) <= 64
            && !s.chars().any(|c| (c as u32) <= 0x1f || c == '\u{7f}')
    })
}

/// boatIdentity.js `boatUid`.
fn boat_uid(v: Option<&Value>) -> bool {
    safe(v).is_some_and(|u| u > 0.0)
}

/// staffTeleport.js `staffLayout`: 'classic', the layout's packs sorted, or null.
fn staff_layout(v: Option<&Value>) -> Option<String> {
    if nullish(v) || st(v) == Some("classic") {
        return Some("classic".into());
    }
    let s = st(v).filter(|s| js_len(s) <= 128)?;
    let mut parts: Vec<&str> = s.split('+').collect();
    let pack = |p: &str| {
        let mut c = Cur::new(p);
        c.lit("beautiful-")
            && (c.lit("cities") || c.lit("villages"))
            && c.lit("@")
            && c.run(1, usize::MAX, digit)
            && c.lit(".")
            && c.run(1, usize::MAX, digit)
            && c.lit(".")
            && c.run(1, usize::MAX, digit)
            && c.end()
    };
    if parts.len() > 2 || !parts.iter().all(|p| pack(p)) {
        return None;
    }
    let names: Vec<&str> = parts
        .iter()
        .map(|p| p.split('@').next().unwrap_or_default())
        .collect();
    if names.len() == 2 && names.first() == names.get(1) {
        return None;
    }
    parts.sort_unstable();
    Some(parts.join("+"))
}

/// boatIdentity.js `readSailingCabin`.
fn sailing_cabin(v: Option<&Value>) -> Option<Value> {
    let vec3 = |x: Option<&Value>| point(x, 3);
    let hull = at(v, "hull");
    let ok = truthy(v)
        && is(at(v, "v"), 1.0)
        && boat_uid(at(v, "uid"))
        && [2.0, 3.0, 4.0].iter().any(|h| is(hull, *h))
        && vec3(at(v, "origin"))
        && vec3(at(v, "deck"))
        && tp_finite(at(v, "yaw"));
    ok.then(|| {
        json!({ "v": 1, "uid": cv(at(v, "uid")), "hull": cv(hull), "origin": cv(at(v, "origin")), "deck": cv(at(v, "deck")), "yaw": cv(at(v, "yaw")) })
    })
}

/// wire.js `gatePixelOk`.
fn gate_pixel_ok(d: Option<&Value>, px: Option<&Value>, py: Option<&Value>) -> bool {
    let Some(d) = safe(d).filter(|d| *d >= 0.0) else {
        return false;
    };
    let lane = (d / lim::GATE_LANE_SPAN_WIRE as f64).floor();
    let bay = int_in(px, 0.0, 999.0) && int_in(py, 0.0, 499.0);
    (0.0..=8.0).contains(&lane)
        && if lane == 0.0 {
            bay
        } else {
            !bay && world_pixel_ok(px) && world_pixel_ok(py)
        }
}

/// staffTeleport.js `validStaffDestination`.
fn staff_destination(d: Option<&Value>) -> Option<Value> {
    let g = |k: &str| at(d, k);
    let pixel = g("pixel");
    if !truthy(d)
        || !tp_pixel(pixel)
        || !point(g("pos"), 3)
        || !tp_finite(g("yaw"))
        || !tp_finite(g("pitch"))
    {
        return None;
    }
    let mut out = json!({
        "kind": cv(g("kind")), "pixel": { "x": cv(at(pixel, "x")), "y": cv(at(pixel, "y")) },
        "pos": cv(g("pos")), "yaw": cv(g("yaw")), "pitch": cv(g("pitch")),
    });
    let ins = g("ins");
    match st(g("kind"))? {
        "exterior" => {
            let boat = g("boat");
            if !nullish(boat) {
                let b = |k: &str| at(boat, k);
                let owner = token(b("owner"))?;
                if !tp_int(b("slot"), 255.0)
                    || !point(b("local"), 3)
                    || (!nullish(b("uid")) && !boat_uid(b("uid")))
                {
                    return None;
                }
                let mut o = json!({ "owner": owner, "slot": cv(b("slot")) });
                if !nullish(b("uid")) {
                    o["uid"] = cv(b("uid"));
                }
                o["local"] = cv(b("local"));
                out["boat"] = o;
            }
        }
        "interior" => {
            let room_v = g("privateRoom");
            if !nullish(g("sailingCabin")) {
                let cabin = sailing_cabin(g("sailingCabin"))?;
                let uid = st(room_v)
                    .and_then(private_interior_of)
                    .and_then(|r| match r {
                        Private::Boat(u) => Some(u),
                        _ => None,
                    });
                let owner = token(g("cabinOwner"))?;
                if uid.is_none() || uid != cabin["uid"].as_f64() {
                    return None;
                }
                out["sailingCabin"] = cabin;
                out["privateRoom"] = cv(room_v);
                out["cabinOwner"] = owner.into();
                return Some(out);
            }
            let layout = staff_layout(g("layout"))?;
            let b = g("door");
            let door = |k: &str| at(b, k);
            if !truthy(b)
                || !tp_int(door("blockIndex"), 65535.0)
                || !tp_int(door("recordIndex"), 65535.0)
                || !tp_int(door("doorIndex"), 65535.0)
                || !tp_int(door("buildingKey"), U32_MAX)
            {
                return None;
            }
            let room = !nullish(room_v);
            if room {
                match st(room_v).and_then(private_interior_of) {
                    Some(Private::Room(k)) if Some(k) == numf(door("buildingKey")) => {}
                    _ => return None,
                }
            }
            if !nullish(ins) && (room || !instance_word(ins)) {
                return None;
            }
            if !nullish(g("layout")) {
                out["layout"] = layout.into();
            }
            out["door"] = json!({
                "blockIndex": cv(door("blockIndex")), "recordIndex": cv(door("recordIndex")),
                "doorIndex": cv(door("doorIndex")), "buildingKey": cv(door("buildingKey")),
            });
            if room {
                out["privateRoom"] = cv(room_v);
            }
            if !nullish(ins) {
                out["ins"] = cv(ins);
            }
        }
        "dungeon" => {
            let key = g("locationKey");
            let key_ok = |s: &str| {
                let mut c = Cur::new(s);
                c.lit("dungeon:") && c.zero_or_whole(9).is_some() && c.end()
            };
            if !tp_int(g("mapId"), U32_MAX)
                || (!nullish(key) && !key_ok(&coerce(key)))
                || (!nullish(ins) && !instance_word(ins))
            {
                return None;
            }
            out["mapId"] = cv(g("mapId"));
            if !nullish(key) {
                out["locationKey"] = cv(key);
            }
            if !nullish(ins) {
                out["ins"] = cv(ins);
            }
            if g("whole") == Some(&Value::Bool(true)) || !nullish(ins) {
                out["whole"] = true.into();
            }
        }
        "gate" => {
            let gate = g("gate");
            let f = |k: &str| at(gate, k);
            let near = f("near");
            if !truthy(gate)
                || !tp_int(f("day"), U32_MAX)
                || !gate_pixel_ok(f("day"), f("px"), f("py"))
                || !point(f("spot"), 2)
                || (!nullish(near) && st(near) != Some("") && label(near).is_none())
            {
                return None;
            }
            if !nullish(f("c")) && !tp_int(f("c"), GATE_COURTS_MAX - 1.0) {
                return None;
            }
            let mut o = json!({
                "day": cv(f("day")), "px": cv(f("px")), "py": cv(f("py")), "spot": cv(f("spot")),
                "near": if nullish(near) { "".into() } else { cv(near) },
            });
            if truthy(f("c")) {
                o["c"] = cv(f("c"));
            }
            out["gate"] = o;
        }
        "abyss" => {
            let a = g("abyss");
            let f = |k: &str| at(a, k);
            let ok = truthy(a)
                && world_pixel_ok(f("PitMapX"))
                && world_pixel_ok(f("PitMapY"))
                && tp_int(f("TemplateMapX"), 999.0)
                && tp_int(f("TemplateMapY"), 499.0)
                && tp_int(f("TemplateRegionIndex"), 61.0)
                && tp_int(f("TemplateLocationIndex"), 65535.0)
                && tp_finite(f("ReturnWorldX"))
                && tp_finite(f("ReturnWorldZ"))
                && tp_finite(f("ReturnPitDepth"))
                && numf(f("ReturnPitDepth")).is_some_and(|x| x >= 0.0)
                && label(f("DungeonName")).is_some();
            if !ok {
                return None;
            }
            out["abyss"] = json!({
                "Active": true, "PitMapX": cv(f("PitMapX")), "PitMapY": cv(f("PitMapY")),
                "TemplateMapX": cv(f("TemplateMapX")), "TemplateMapY": cv(f("TemplateMapY")),
                "TemplateRegionIndex": cv(f("TemplateRegionIndex")), "TemplateLocationIndex": cv(f("TemplateLocationIndex")),
                "ReturnWorldX": cv(f("ReturnWorldX")), "ReturnWorldZ": cv(f("ReturnWorldZ")),
                "HasReturnPitDepth": f("HasReturnPitDepth") == Some(&Value::Bool(true)),
                "ReturnPitDepth": cv(f("ReturnPitDepth")), "DungeonName": cv(f("DungeonName")), "RecallBinding": null,
            });
        }
        _ => return None,
    }
    Some(out)
}

/// staffTeleport.js `validStaffTeleportIn`.
pub fn valid_staff_teleport_in(v: &Value) -> Value {
    staff_teleport_in(v).unwrap_or(Value::Null)
}

fn staff_teleport_in(v: &Value) -> Option<Value> {
    let g = |k: &str| at(Some(v), k);
    let k = st(g("k"));
    let error = |k: &str| st(g(k)).filter(|e| STAFF_TP_ERRORS.contains(e));
    match k {
        Some("pull") if token(g("nonce")).is_some() => {
            let dest = staff_destination(g("dest"))?;
            let nonce = cv(g("nonce"));
            if ["id", "acct", "name"]
                .iter()
                .filter(|k| !nullish(g(k)))
                .count()
                != 1
            {
                return None;
            }
            if let Some(id) = token(g("id")) {
                return Some(json!({ "k": "pull", "nonce": nonce, "id": id, "dest": dest }));
            }
            if let Some(acct) = token(g("acct")) {
                return Some(json!({ "k": "pull", "nonce": nonce, "acct": acct, "dest": dest }));
            }
            label(g("name"))
                .map(|n| json!({ "k": "pull", "nonce": nonce, "name": js_trim(n), "dest": dest }))
        }
        Some("landed") if token(g("ticket")).is_some() => {
            let ticket = cv(g("ticket"));
            if let Some(no) = error("no") {
                return Some(json!({ "k": "landed", "ticket": ticket, "no": no }));
            }
            nullish(g("no")).then(|| json!({ "k": "landed", "ticket": ticket }))
        }
        Some("ask") if token(g("nonce")).is_some() => {
            let mut out = json!({ "k": "ask", "nonce": cv(g("nonce")) });
            if let (Some(id), true) = (token(g("id")), nullish(g("name"))) {
                out["id"] = id.into();
                if is(g("nt"), 1.0) {
                    out["nt"] = num(1.0);
                }
                if is(g("cap"), 1.0) {
                    out["cap"] = num(1.0);
                }
                return Some(out);
            }
            let name = label(g("name")).filter(|_| nullish(g("id")))?;
            out["name"] = js_trim(name).into();
            if is(g("nt"), 1.0) {
                out["nt"] = num(1.0);
            }
            Some(out)
        }
        Some("answer") if token(g("ticket")).is_some() => {
            let ticket = cv(g("ticket"));
            if let Some(e) = error("error") {
                return Some(json!({ "k": "answer", "ticket": ticket, "error": e }));
            }
            staff_destination(g("dest"))
                .map(|dest| json!({ "k": "answer", "ticket": ticket, "dest": dest }))
        }
        _ => None,
    }
}

/// staffTeleport.js `validStaffTeleportOut`.
pub fn valid_staff_teleport_out(v: &Value) -> Value {
    staff_teleport_out(v).unwrap_or(Value::Null)
}

fn staff_teleport_out(v: &Value) -> Option<Value> {
    let g = |k: &str| at(Some(v), k);
    let k = st(g("k"));
    if let (Some("capture"), Some(t)) = (k, token(g("ticket"))) {
        return Some(json!({ "k": "capture", "ticket": t }));
    }
    if let (Some("pull"), Some(t)) = (k, token(g("ticket"))) {
        return staff_destination(g("dest"))
            .map(|dest| json!({ "k": "pull", "ticket": t, "dest": dest }));
    }
    let nonce = token(g("nonce")).filter(|_| k == Some("result"))?;
    if let Some(e) = st(g("error")).filter(|e| STAFF_TP_ERRORS.contains(e)) {
        return Some(json!({ "k": "result", "nonce": nonce, "error": e }));
    }
    let (id, name) = (token(g("id"))?, label(g("name"))?);
    let mut who = json!({ "k": "result", "nonce": nonce, "id": id, "name": name });
    if let Some(acct) = token(g("acct")) {
        who["acct"] = acct.into();
    }
    if is(g("pulled"), 1.0) {
        who["pulled"] = num(1.0);
        return Some(who);
    }
    if st(g("via")) == Some("note") {
        who["via"] = "note".into();
        who["note"] = party_pose(g("note"))?;
        who["ag"] = safe(g("ag"))
            .filter(|a| *a >= 0.0)
            .map_or(num(0.0), |_| cv(g("ag")));
        return Some(who);
    }
    who["dest"] = staff_destination(g("dest"))?;
    if let Some(fb) = st(g("fb")).filter(|f| STAFF_TP_FALLBACKS.contains(f)) {
        who["fb"] = fb.into();
    }
    Some(who)
}

// ---------------------------------------------------------------- staff follow

const FOLLOW_KINDS: [&str; 5] = ["on", "note", "in", "out", "gone"];

/// staffFollow.js `validFollowOut`.
pub fn valid_follow_out(v: &Value) -> Value {
    follow_out(v).unwrap_or(Value::Null)
}

fn follow_out(v: &Value) -> Option<Value> {
    let g = |k: &str| at(Some(v), k);
    if st(g("t")) != Some("fol") {
        return None;
    }
    let k = st(g("k")).filter(|k| FOLLOW_KINDS.contains(k))?;
    let sub = st(g("sub")).filter(|s| id_re(s))?;
    match k {
        "on" | "gone" => Some(json!({ "k": k, "sub": sub })),
        "note" => {
            let p = party_pose(g("p"))?;
            let ag = safe(g("ag"))
                .filter(|a| *a >= 0.0)
                .map_or(num(0.0), |_| cv(g("ag")));
            Some(json!({ "k": "note", "sub": sub, "p": p, "ag": ag }))
        }
        _ => {
            // staffFollow.js validFollowSay, then a room a spectator can stand in
            let room = st(g("room")).filter(|r| {
                js_len(r) <= 128 && all(r, 1, usize::MAX, |c| word(c) || b":.,#@+-".contains(&c))
            })?;
            if !standing_room(g("room")) {
                return None;
            }
            let mut out = json!({ "sub": sub, "k": k, "room": room });
            if int_in(g("ly"), 1.0, 63.0) {
                out["ly"] = cv(g("ly"));
            }
            if let Some(id) = st(g("id")).filter(|s| id_re(s)) {
                out["id"] = id.into();
            }
            Some(out)
        }
    }
}

// ---------------------------------------------------------------- relay settings

const RELAY_CFG_KEYS: [&str; 27] = [
    "bossBody",
    "gateRole",
    "serpentRole",
    "sdRole",
    "gateThread",
    "serpentThread",
    "sdThread",
    "egThread",
    "ktRole",
    "ktThread",
    "egDrain",
    "groundGate",
    "grantMode",
    "grantRoll",
    "grantStrip",
    "grantDoor",
    "cellSeed",
    "leaseDoor",
    "lootDoor",
    "sdCollapse",
    "ownMode",
    "claims",
    "moves",
    "eventKills",
    "arenaPvp",
    "stockLaw",
    "bossBlows",
];
const RELAY_CFG_VALUE_MAX: usize = 512;

/// A setting's key, when `v` names one.
fn cfg_key(v: &Value) -> Option<&str> {
    st(at(Some(v), "k")).filter(|k| RELAY_CFG_KEYS.contains(k))
}

/// A setting's value: a string 512 units at most.
fn cfg_value(v: &Value) -> Option<&str> {
    st(at(Some(v), "v")).filter(|s| js_len(s) <= RELAY_CFG_VALUE_MAX)
}

/// relayCfg.js `validRelayCfgIn`.
pub fn valid_relay_cfg_in(v: &Value) -> Value {
    let Some(k) = cfg_key(v) else {
        return Value::Null;
    };
    if at(Some(v), "v") == Some(&Value::Null) {
        return json!({ "k": k, "v": null });
    }
    cfg_value(v).map_or(Value::Null, |s| json!({ "k": k, "v": s }))
}

/// relayCfg.js `validRelayCfgOut`.
pub fn valid_relay_cfg_out(v: &Value) -> Value {
    let Some(k) = cfg_key(v) else {
        return Value::Null;
    };
    if let Some(e) = st(at(Some(v), "error")) {
        return json!({ "k": k, "error": js_slice(e, 120) });
    }
    cfg_value(v).map_or(Value::Null, |s| json!({ "k": k, "v": s }))
}

// ---------------------------------------------------------------- spawn grants

const GRANT_KINDS: [(&str, f64); 16] = [
    ("enc", 4.0),
    ("camp", 8.0),
    ("band", 24.0),
    ("bounty", 8.0),
    ("loose", 12.0),
    ("site", 9.0),
    ("managed", 8.0),
    ("giant", 10.0),
    ("rev", 4.0),
    ("quest", 1.0),
    ("ally", 4.0),
    ("watch", 10.0),
    ("kept", 24.0),
    ("encr", 4.0),
    ("star", 24.0),
    ("delve", 12.0),
];
const GRANT_REFUSALS: [&str; 10] = [
    "kind", "size", "bucket", "ceiling", "unsigned", "sender", "cell", "expired", "member", "marks",
];
const GRANT_MODES: [&str; 3] = ["off", "measure", "enforce"];
const GRANT_ASK_ID_MAX: f64 = 2_147_483_647.0;
const GRANT_RENEW_MAX: usize = 32;
const GRANT_CHAMPION_TRAITS: f64 = 5.0;
const RENOWN_MAX: f64 = 50.0;
const CHARACTER_LEVEL_MAX: f64 = 1000.0;

/// grantLaw.js `validGrant`.
fn grant(v: &Value) -> Option<Value> {
    let o = v.as_object()?;
    let g = |k: &str| o.get(k);
    let k = st(g("k"))?;
    let max = GRANT_KINDS.iter().find(|(n, _)| *n == k)?.1;
    if !int_in(g("g"), 0.0, 2_147_483_647.0) || !st(g("o")).is_some_and(id_re) {
        return None;
    }
    // roomOf(`/room/${q}`) === q: the room key's own shape
    let q = st(g("q")).filter(|q| {
        all(q, 1, 80, |c| {
            c.is_ascii_alphanumeric() || b"_.,:+-".contains(&c)
        })
    })?;
    let a = st(g("a")).filter(|a| a.is_empty() || id_re(a))?;
    let [p0, p1] = g("p")?.as_array()?.as_slice() else {
        return None;
    };
    if !world_pixel_ok(Some(p0)) || !world_pixel_ok(Some(p1)) {
        return None;
    }
    if !int_in(g("m"), 0.0, SAFE_MAX) || !int_in(g("x"), 1.0, SAFE_MAX) {
        return None;
    }
    if !(is(g("l"), 0.0) || int_in(g("l"), 1.0, CHARACTER_LEVEL_MAX))
        || !(is(g("r"), 0.0) || int_in(g("r"), 1.0, RENOWN_MAX))
    {
        return None;
    }
    let n = numf(g("n")).filter(|_| int_in(g("n"), 1.0, max))?;
    let e = numf(g("e")).filter(|_| int_in(g("e"), 0.0, (2f64).powf(n) - 1.0))?;
    if !int_in(g("s"), 0.0, U32_MAX) {
        return None;
    }
    let c = g("c")?.as_array()?;
    if c.len() as f64 != n {
        return None;
    }
    for (i, t) in c.iter().enumerate() {
        // an elite is never a champion
        let elite = ((e as u64) >> i) & 1 == 1;
        if !int_in(Some(t), -1.0, GRANT_CHAMPION_TRAITS - 1.0) || (elite && !is(Some(t), -1.0)) {
            return None;
        }
    }
    if !int_in(g("h"), -1.0, n - 1.0) {
        return None;
    }
    let sg = g("sg");
    if sg.is_some() && !st(sg).is_some_and(|s| all(s, 86, 86, id_char)) {
        return None;
    }
    let mut out = json!({
        "g": cv(g("g")), "o": cv(g("o")), "q": q, "a": a, "k": k, "p": [p0, p1], "m": cv(g("m")), "l": cv(g("l")),
        "r": cv(g("r")), "n": cv(g("n")), "s": cv(g("s")), "e": cv(g("e")), "c": c, "h": cv(g("h")), "x": cv(g("x")),
    });
    if sg.is_some() {
        out["sg"] = cv(sg);
    }
    Some(out)
}

/// grantLaw.js `validGrantOut`.
pub fn valid_grant_out(v: &Value) -> Value {
    grant_out(v).unwrap_or(Value::Null)
}

fn grant_out(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    let g = |k: &str| m.get(k);
    if !int_in(g("id"), 0.0, GRANT_ASK_ID_MAX) {
        return None;
    }
    let id = cv(g("id"));
    let k = st(g("k"));
    let gm = st(g("gm")).filter(|x| GRANT_MODES.contains(x));
    match k? {
        "off" => Some(json!({ "k": "off", "id": id })),
        "no" => {
            let r = st(g("r")).filter(|r| GRANT_REFUSALS.contains(r))?;
            let mut out = json!({ "k": "no", "id": id, "r": r });
            if let Some(gm) = gm {
                out["gm"] = gm.into();
            }
            Some(out)
        }
        kind @ ("ok" | "heir") => {
            let mut out = json!({ "k": kind, "id": id, "gr": grant(g("gr")?)? });
            if let (Some(gm), "ok") = (gm, kind) {
                out["gm"] = gm.into();
            }
            Some(out)
        }
        kind @ ("renew" | "carry") => {
            let list = g("grs")?.as_array()?;
            if list.len() > GRANT_RENEW_MAX {
                return None;
            }
            // a null in the list stands for itself; anything else must be a grant
            let grs = list
                .iter()
                .map(|x| {
                    if x.is_null() {
                        Some(Value::Null)
                    } else {
                        grant(x)
                    }
                })
                .collect::<Option<Vec<_>>>()?;
            Some(json!({ "k": kind, "id": id, "grs": grs }))
        }
        _ => None,
    }
}

// ---------------------------------------------------------------- receipts and proofs

const WATCH_RECEIPT_MAX: usize = 400;
const WATCH_RECEIPT_TTL_S: f64 = 172_800.0;
const MAUL_PROOF_MAX: usize = 400;
const MAUL_PROOF_TTL_S: f64 = 3600.0;
const GS_PASS_MAX: usize = 512;

/// identityToken.js `bytesFromB64url`: base64url without padding, as `atob` reads it (stray low bits ignored).
fn b64url(s: &str) -> Option<Vec<u8>> {
    if s.is_empty() || !s.bytes().all(id_char) || s.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.bytes() {
        let six = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' => 62,
            _ => 63,
        };
        acc = (acc << 6) | u32::from(six);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// `JSON.parse(new TextDecoder().decode(b64url(part)))`: invalid UTF-8 reads as U+FFFD and a leading BOM is dropped.
fn b64_json(part: &str) -> Option<Value> {
    let raw = b64url(part)?;
    let text = String::from_utf8_lossy(&raw);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    serde_json::from_str::<Value>(text).ok().map(norm)
}

/// A receipt's three dot-separated parts under its version, or none.
fn receipt_parts<'a>(r: &'a Value, version: &str, max: usize) -> Option<[&'a str; 3]> {
    let r = r.as_str().filter(|r| js_len(r) <= max)?;
    let parts: Vec<&str> = r.split('.').collect();
    let [v, body, sig] = parts.as_slice() else {
        return None;
    };
    (*v == version).then_some([*v, *body, *sig])
}

/// watchReceipt.js `watchPixelOk`: a world pixel outside the veil.
fn watch_pixel_ok(x: Option<&Value>, y: Option<&Value>) -> bool {
    let (Some(x), Some(y)) = (safe(x), safe(y)) else {
        return false;
    };
    let veiled = (64.0..8128.0).contains(&x) && (-7680.0..-2688.0).contains(&y);
    x.abs() < B && y.abs() < B && !veiled
}

/// watchReceipt.js `watchReceiptValid`.
fn watch_valid(c: &Obj) -> bool {
    let g = |k: &str| c.get(k);
    let (i, e) = (safe(g("i")), safe(g("e")));
    ["n", "k", "t", "o", "d", "b", "w"]
        .iter()
        .all(|k| !c.contains_key(*k))
        && st(g("s")).is_some_and(id_re)
        && watch_pixel_ok(g("x"), g("y"))
        && int_in(g("c"), 0.0, U32_MAX)
        && matches!((i, e), (Some(i), Some(e)) if e > i && e - i <= WATCH_RECEIPT_TTL_S)
}

/// watchReceipt.js `readWatchReceipt`.
pub fn read_watch_receipt(v: &Value) -> Value {
    let Some([_, body, sig]) = receipt_parts(v, "k1", WATCH_RECEIPT_MAX) else {
        return Value::Null;
    };
    match b64_json(body) {
        Some(Value::Object(mut c)) if watch_valid(&c) => {
            c.insert("signed".into(), (!sig.is_empty()).into());
            Value::Object(c)
        }
        _ => Value::Null,
    }
}

/// maulProof.js `maulProofValid`.
fn maul_valid(c: &Obj) -> bool {
    let g = |k: &str| c.get(k);
    let (i, e) = (safe(g("i")), safe(g("e")));
    c.keys().all(|k| ["s", "n", "i", "e"].contains(&k.as_str()))
        && st(g("s")).is_some_and(id_re)
        && st(g("n")).is_some_and(|n| all(n, 16, 16, hex))
        && matches!((i, e), (Some(i), Some(e)) if e > i && e - i <= MAUL_PROOF_TTL_S)
}

/// maulProof.js `readMaulProof`.
pub fn read_maul_proof(v: &Value) -> Value {
    let Some([_, body, sig]) = receipt_parts(v, "o1", MAUL_PROOF_MAX) else {
        return Value::Null;
    };
    if sig.is_empty() {
        return Value::Null;
    }
    match b64_json(body) {
        Some(Value::Object(c)) if maul_valid(&c) => Value::Object(c),
        _ => Value::Null,
    }
}

/// gsPass.js `gsPassOf(m, 'world:12,34')`.
pub fn gs_pass_of(v: &Value) -> Value {
    st(at(Some(v), "gp"))
        .filter(|p| js_len(p) <= GS_PASS_MAX)
        .map_or(
            Value::Null,
            |pass| json!({ "room": "world:12,34", "pass": pass }),
        )
}
