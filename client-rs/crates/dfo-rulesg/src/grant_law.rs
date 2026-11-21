//! The spawn grant's law as the client runs it (src/net/grantLaw.js): the reader's half. A grant is the relay's
//! word, signed; the client checks it and stands what it says, never mints one.
//!
//! Here: the signed bytes and the signature's check (`grantBytes`, `verifyGrant`), the reader's check past the
//! signature (`grantRefusal`, `grantMarksAllow`), a member's dice (`grantRng`, `grantDice`), a grant as the wire
//! carries it (`wireGrant`), an elite member (`grantElite`), whether a relay reads a grant's pixel back
//! (`grantPixelReadBack`), a stand's kind by its shape (`grantKindOf`), the relay versions (`relaySupportsGrant*`) and
//! the reader's and owner's numbers.
//!
//! Elsewhere already: `validGrant` and `GRANT_KINDS` (dfo-wire `gs::grant`), `validGrantOut` (dfo-wire
//! `relay::law::hub`), `validGrantAsk`, `grantModeOf` and the ask's gate (dfo-net's relay `send_grant`, its frames).
//! Left out as the relay's alone: `signGrant`, `grantSignedHere`, `grantMintGate`, `grantMarks`, `grantMarksFor`,
//! `grantKindRolled`, `grantRenewed`, `grantCarried`, `grantHanded`, `grantBucketIdle`, `grantGateKept`,
//! `grantGateOf`, the kinds' rates, caps and `hostile`, `GRANT_CELL_CEILING`, `GRANT_CFG_TTL_MS`, `GRANT_GATE_*`.

use dfo_items::js::{strict_eq, truthy};
use dfo_js::{num_str, to_uint32};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde_json::{Map, Value};

/// `GRANT_SIG_V`: the version leading the signed bytes.
pub const GRANT_SIG_V: &str = "spawn-grant1";
/// `GRANT_TTL_MS`: a grant's life.
pub const GRANT_TTL_MS: f64 = 10.0 * 60.0 * 1000.0;
/// `GRANT_SKEW_MS`: a grant is believed this long past its `x`.
pub const GRANT_SKEW_MS: f64 = 60.0 * 1000.0;
/// `GRANT_OPEN_KINDS`: the kinds a world room refuses.
pub const GRANT_OPEN_KINDS: [&str; 6] = ["enc", "camp", "bounty", "giant", "encr", "star"];
/// `GRANT_ROOM_KINDS`: the kinds the open country refuses.
pub const GRANT_ROOM_KINDS: [&str; 1] = ["delve"];
/// `GRANT_REFUSALS`: what a refusal says, the relay's mint and a reader's.
pub const GRANT_REFUSALS: [&str; 10] =
    ["kind", "size", "bucket", "ceiling", "unsigned", "sender", "cell", "expired", "member", "marks"];
/// `GRANT_DICE`: the dice a granted member is drawn with, each its own stream.
pub const GRANT_DICE: [&str; 4] = ["species", "level", "weapon", "health"];
/// `GRANT_MARKLESS`: the kinds whose members roll no marks; their marks are believed.
pub const GRANT_MARKLESS: [&str; 5] = ["quest", "ally", "rev", "watch", "kept"];
/// `GRANT_RELAY_MIN`: the first relay that takes the `grant` frame.
pub const GRANT_RELAY_MIN: i64 = 218;
/// `GRANT_STATS_RELAY_MIN`: the first relay that takes a tally's `stats`.
pub const GRANT_STATS_RELAY_MIN: i64 = 223;
/// `STAR_GRANT_RELAY_MIN`: the first relay that mints the `star` kind.
pub const STAR_GRANT_RELAY_MIN: i64 = 238;
/// `GRANT_WORLD_RELAY_MIN`: the first relay that reads a grant's pixel past the Bay.
pub const GRANT_WORLD_RELAY_MIN: i64 = dfo_wire::relay::limits::WORLD_WIDE_RELAY_MIN;
/// `GRANT_ASK_ID_MAX`, `GRANT_RENEW_MAX`: an ask's number's top, and the most grants one renew or carry names.
pub const GRANT_ASK_ID_MAX: f64 = 2_147_483_647.0;
pub const GRANT_RENEW_MAX: usize = 32;
/// A reader's tally: the most rows, how often it is handed on (ms), the most refusals a row says.
pub const GRANT_TALLY_ROWS_MAX: usize = 32;
pub const GRANT_TALLY_MS: f64 = 10.0 * 60.0 * 1000.0;
pub const GRANT_TALLY_COUNT_MAX: f64 = 10_000.0;
/// `GRANT_READER_REFUSALS`: the reasons a reader refuses for, a tally's words.
pub const GRANT_READER_REFUSALS: [&str; 10] =
    ["unsigned", "sender", "cell", "expired", "member", "marks", "dice", "twice", "ungranted", "stats"];
/// `GRANT_CASE_REASONS`: the reasons only a changed client gives.
pub const GRANT_CASE_REASONS: [&str; 6] = ["unsigned", "sender", "member", "marks", "twice", "stats"];
/// `GRANT_STANDDOWN_REASONS`: what an enforcing reader stands down.
pub const GRANT_STANDDOWN_REASONS: [&str; 7] = ["unsigned", "sender", "member", "marks", "twice", "stats", "ungranted"];
/// `GRANT_HZ_MAX`, `GRANT_BURST_MAX`: a socket's asks a second at the relay, and its burst.
pub const GRANT_HZ_MAX: f64 = 2.0;
pub const GRANT_BURST_MAX: f64 = 8.0;
/// `GRANT_WAIT_MS`: how long a stand waits on its grant before it stands on its own rolls.
pub const GRANT_WAIT_MS: f64 = 1500.0;
/// `GRANT_RENEW_LEAD_MS`: how long before a live grant's expiry its owner asks it signed again.
pub const GRANT_RENEW_LEAD_MS: f64 = 2.0 * 60.0 * 1000.0;
/// `GRANT_FRAME_GRANTS_MAX`: the most grants one foes frame carries.
pub const GRANT_FRAME_GRANTS_MAX: usize = 32;
/// identityToken.js `SIG_BYTES`: an Ed25519 signature's length.
const SIG_BYTES: usize = 64;

/// `relaySupportsGrant(v)`: does the relay at version `v` take a grant's ask?
pub fn relay_supports_grant(v: Option<&str>) -> bool {
    dfo_net::rooms::relay_at_least(v, GRANT_RELAY_MIN)
}
/// `relaySupportsGrantStats(v)`.
pub fn relay_supports_grant_stats(v: Option<&str>) -> bool {
    dfo_net::rooms::relay_at_least(v, GRANT_STATS_RELAY_MIN)
}
/// `relaySupportsStarGrant(v)`.
pub fn relay_supports_star_grant(v: Option<&str>) -> bool {
    dfo_net::rooms::relay_at_least(v, STAR_GRANT_RELAY_MIN)
}
/// `relaySupportsGrantWorld(v)` (wire.js `relaySupportsWorldWide`).
pub fn relay_supports_grant_world(v: Option<&str>) -> bool {
    dfo_net::rooms::relay_at_least(v, GRANT_WORLD_RELAY_MIN)
}

fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    v.and_then(Value::as_f64)
        .is_some_and(|x| x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0 && x >= lo && x <= hi)
}

/// `grantPixelReadBack(g, world)`: does a relay read grant `g`'s pixel back - any pixel where it reads the world,
/// else the Bay's own map alone.
pub fn grant_pixel_read_back(g: &Value, world: bool) -> bool {
    // BAY-OWN: a relay before the world-wide one reads only the Bay's own map, 1000 x 500 pixels
    world || (int_in(g.pointer("/p/0"), 0.0, 999.0) && int_in(g.pointer("/p/1"), 0.0, 499.0))
}

/// `grantKindOf(o)`: a stand's kind by its own shape, for a caller that names none.
pub fn grant_kind_of(o: &Value) -> &'static str {
    let t = |k: &str| truthy(o.get(k));
    if t("allied") {
        "ally"
    } else if t("questBehaviour") {
        "quest"
    } else if o.get("zoneGiant").is_some_and(|v| !v.is_null()) {
        "giant"
    } else if t("revenant") {
        "rev"
    } else if t("kept") {
        "kept"
    } else if t("managed") {
        "managed"
    } else if t("delve") {
        "delve"
    } else if t("replacing") || t("loose") {
        "loose"
    } else if t("site") || t("placed") {
        "site"
    } else {
        "band"
    }
}

/// JS `String(v)` for a read grant's field: a number's shortest digits, a string as it is.
fn text(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Null) => "null".into(),
        _ => "undefined".into(),
    }
}

/// `grantBytes(g)`: the signed bytes, every field but `sg` in one fixed order.
pub fn grant_bytes(g: &Value) -> String {
    let f = |k: &str| text(g.get(k));
    let p = |i: usize| text(g.get("p").and_then(|p| p.get(i)));
    let c = g.get("c").and_then(Value::as_array).map_or(String::new(), |c| {
        c.iter().map(|x| if x.is_null() { String::new() } else { text(Some(x)) }).collect::<Vec<_>>().join(",")
    });
    format!(
        "{GRANT_SIG_V}\n{}|{}|{}|{}|{}|{},{}|{}|{}|{}|{}|{}|{}|{c}|{}|{}",
        f("g"),
        f("o"),
        f("q"),
        f("a"),
        f("k"),
        p(0),
        p(1),
        f("m"),
        f("l"),
        f("r"),
        f("n"),
        f("s"),
        f("e"),
        f("h"),
        f("x")
    )
}

/// `verifyGrant(g, publicKey)`: whether `g.sg` is the relay's Ed25519 signature over the grant read whole, under the
/// relay's raw 32-byte public key. A key that is not 32 bytes or not a point verifies nothing. Never panics.
pub fn verify_grant(g: &Value, public_key: Option<&[u8]>) -> bool {
    let Some(key) = public_key else { return false };
    if !dfo_wire::gs::grant::valid_grant(g) {
        return false;
    }
    let Some(sg) = g.get("sg").and_then(Value::as_str) else { return false };
    let decoded = dfo_netrest::side::util::b64url_decode(sg);
    let Some(sig) = decoded.and_then(|b| <[u8; SIG_BYTES]>::try_from(b).ok()) else { return false };
    let Some(key) = <[u8; 32]>::try_from(key).ok().and_then(|k| VerifyingKey::from_bytes(&k).ok()) else {
        return false;
    };
    key.verify(grant_bytes(g).as_bytes(), &Signature::from_bytes(&sig)).is_ok()
}

/// Where a reader stands when it checks a member: the sender, its cell, the cover its socket holds (its node or its
/// room; `None` is the cell), its clock and the member's index.
#[derive(Clone, Debug)]
pub struct GrantAt<'a> {
    pub from: &'a str,
    pub cell: &'a str,
    pub cover: Option<&'a str>,
    pub now_ms: f64,
    pub i: f64,
}

/// `grantRefusal(g, at)`: why member `i` of grant `g` may not stand - "sender", "cell", "expired", "member" - or None.
pub fn grant_refusal(g: &Value, at: &GrantAt) -> Option<&'static str> {
    if !strict_eq(g.get("o"), Some(&Value::String(at.from.into()))) {
        return Some("sender");
    }
    let cover = at.cover.unwrap_or(at.cell);
    if !g.get("q").and_then(Value::as_str).is_some_and(|q| dfo_net::relay::covers_cell(cover, q)) {
        return Some("cell");
    }
    let x = dfo_items::js::to_number(g.get("x"));
    // a NaN clock is expired, as the JS's `!(nowMs <= x + skew)`
    let fresh = at.now_ms <= x + GRANT_SKEW_MS;
    if !fresh {
        return Some("expired");
    }
    let n = dfo_items::js::to_number(g.get("n"));
    let h = dfo_items::js::to_number(g.get("h"));
    let i = at.i;
    if !i.is_finite() || i.fract() != 0.0 || i < 0.0 || i >= n || (h >= 0.0 && i != h) {
        return Some("member");
    }
    None
}

/// `grantElite(g, i)`: is member `i` of grant `g` an elite?
pub fn grant_elite(g: &Value, i: f64) -> bool {
    let e = to_uint32(dfo_items::js::to_number(g.get("e")));
    (e >> (to_uint32(i) & 31)) & 1 == 1
}

/// `grantMarksAllow(g, i, rec)`: whether a record's elite (`z`) and champion (`cp`) are within member `i`'s grant.
/// A markless kind's are believed; a mark left off is always believed.
pub fn grant_marks_allow(g: &Value, i: f64, rec: &Value) -> bool {
    if g.get("k").and_then(Value::as_str).is_some_and(|k| GRANT_MARKLESS.contains(&k)) {
        return true;
    }
    let elite_ok = !truthy(rec.get("z")) || grant_elite(g, i);
    let cp = rec.get("cp").filter(|v| !v.is_null());
    // `g.c[i]`: an index only for a whole number, as a property key reads it
    let ci = (i.fract() == 0.0 && i >= 0.0).then(|| g.get("c").and_then(|c| c.get(i as usize))).flatten();
    elite_ok && cp.is_none_or(|cp| strict_eq(Some(cp), ci))
}

/// `wireGrant(g)`: a grant as the wire carries it, its fields alone in a fresh object (absent fields left out).
pub fn wire_grant(g: &Value) -> Value {
    let mut out = Map::new();
    for k in ["g", "o", "q", "a", "k", "p", "m", "l", "r", "n", "s", "e", "c", "h", "x"] {
        let v = match k {
            // `[g.p[0], g.p[1]]`: two places, a missing one null
            "p" => Some(Value::Array(
                (0..2).map(|i| g.get("p").and_then(|p| p.get(i)).cloned().unwrap_or(Value::Null)).collect(),
            )),
            _ => g.get(k).cloned(),
        };
        if let Some(v) = v {
            out.insert(k.into(), v);
        }
    }
    if let Some(sg) = g.get("sg").filter(|v| v.is_string()) {
        out.insert("sg".into(), sg.clone());
    }
    Value::Object(out)
}

/// FNV-1a over the parts' UTF-16 text, each part closed by 0x2c (`grantHash`, eliteFoes.js `eliteHash`).
fn grant_hash(parts: &[&str]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for p in parts {
        for u in p.encode_utf16() {
            h ^= u32::from(u);
            h = h.wrapping_mul(0x0100_0193);
        }
        h ^= 0x2c;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// `grantRng(s, salt)`: a grant's seeded [0, 1) stream for one purpose (mulberry32 on `grantHash`).
#[derive(Clone, Debug)]
pub struct GrantRng(u32);

impl GrantRng {
    /// The stream for seed `s` (read `s >>> 0`) and `salt`.
    pub fn new(s: f64, salt: &str) -> Self {
        GrantRng(grant_hash(&["grant", &num_str(f64::from(to_uint32(s))), salt]))
    }
    /// The next draw.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// `grantDice(s, i)`: member `i`'s dice, one stream per GRANT_DICE word.
#[derive(Clone, Debug)]
pub struct GrantDice {
    pub species: GrantRng,
    pub level: GrantRng,
    pub weapon: GrantRng,
    pub health: GrantRng,
}

/// `grantDice(s, i)`.
pub fn grant_dice(s: f64, i: f64) -> GrantDice {
    let d = |w: &str| GrantRng::new(s, &format!("{w}:{}", num_str(i)));
    GrantDice { species: d("species"), level: d("level"), weapon: d("weapon"), health: d("health") }
}
